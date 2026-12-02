//! 系统概览仓库适配器。

use std::time::Instant;

use async_trait::async_trait;
use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use redis::AsyncCommands;
use sea_orm::sea_query::{Expr, SimpleExpr};
use sea_orm::{
    ColumnTrait, EntityTrait, FromQueryResult, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
};
use server_config::Config;
use server_global::global::{self, GLOBAL_PRIMARY_REDIS, GLOBAL_PRIMARY_S3};
use server_model::entities::sea_orm_active_enums::Status;
use server_model::entities::{sys_login_log, sys_user, tb_scheduled_task_record, tb_user};

use super::errors::DashboardError;
use super::ports::{
    DashboardCachePort, DashboardHealthData, DashboardHealthServiceType, DashboardHealthStatus,
    DashboardRepositoryPort, DashboardStatsData, DashboardTrendData,
};
use crate::{db_helper, helper::redis_helper};

/// 业务时区固定为 +08:00；数据库时间列按 UTC 无时区值存储。
const BUSINESS_OFFSET_HOURS: i64 = 8;

#[derive(Debug, FromQueryResult)]
struct DailyCountRow {
    day: NaiveDate,
    value: i64,
}

#[derive(Clone, Default)]
pub struct DashboardRepositoryAdapter;

impl DashboardRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }

    fn date_time(date: NaiveDate, time: NaiveTime) -> NaiveDateTime {
        date.and_time(time)
    }

    fn business_now(utc_now: NaiveDateTime) -> NaiveDateTime {
        utc_now + Duration::hours(BUSINESS_OFFSET_HOURS)
    }

    fn to_utc(business_time: NaiveDateTime) -> NaiveDateTime {
        business_time - Duration::hours(BUSINESS_OFFSET_HOURS)
    }

    fn business_day(column: &str) -> SimpleExpr {
        Expr::cust(format!(
            "({column} AT TIME ZONE 'UTC' AT TIME ZONE 'Asia/Shanghai')::date"
        ))
    }

    fn first_day_of_month(date: NaiveDate) -> NaiveDate {
        NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or(date)
    }

    fn first_day_of_next_month(date: NaiveDate) -> NaiveDate {
        let (year, month) = if date.month() == 12 {
            (date.year() + 1, 1)
        } else {
            (date.year(), date.month() + 1)
        };
        NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(date)
    }

    async fn daily_user_counts(
        &self,
        db: &sea_orm::DatabaseConnection,
        from: NaiveDateTime,
        to: NaiveDateTime,
    ) -> Result<Vec<DailyCountRow>, DashboardError> {
        let day = Self::business_day("tb_user.created_at");
        Ok(tb_user::Entity::find()
            .column_as(day.clone(), "day")
            .column_as(tb_user::Column::Id.count(), "value")
            .group_by(day)
            .filter(tb_user::Column::CreatedAt.gte(from))
            .filter(tb_user::Column::CreatedAt.lt(to))
            .into_tuple::<(NaiveDate, i64)>()
            .all(db)
            .await?
            .into_iter()
            .map(|(day, value)| DailyCountRow { day, value })
            .collect())
    }

    async fn daily_login_counts(
        &self,
        db: &sea_orm::DatabaseConnection,
        from: NaiveDateTime,
        to: NaiveDateTime,
    ) -> Result<Vec<DailyCountRow>, DashboardError> {
        let day = Self::business_day("sys_login_log.login_time");
        Ok(sys_login_log::Entity::find()
            .column_as(day.clone(), "day")
            .column_as(sys_login_log::Column::Id.count(), "value")
            .group_by(day)
            .filter(sys_login_log::Column::LoginTime.gte(from))
            .filter(sys_login_log::Column::LoginTime.lt(to))
            .into_tuple::<(NaiveDate, i64)>()
            .all(db)
            .await?
            .into_iter()
            .map(|(day, value)| DailyCountRow { day, value })
            .collect())
    }
    async fn check_database(&self) -> DashboardHealthData {
        let started = Instant::now();
        match db_helper::get_admin_db_connection().await {
            Ok(db) => match db.ping().await {
                Ok(()) => DashboardHealthData {
                    service_type: DashboardHealthServiceType::Database,
                    status: DashboardHealthStatus::Healthy,
                    latency_ms: Some(started.elapsed().as_millis() as u64),
                    error: None,
                },
                Err(error) => DashboardHealthData {
                    service_type: DashboardHealthServiceType::Database,
                    status: DashboardHealthStatus::Unhealthy,
                    latency_ms: Some(started.elapsed().as_millis() as u64),
                    error: Some(error.to_string()),
                },
            },
            Err(error) => DashboardHealthData {
                service_type: DashboardHealthServiceType::Database,
                status: DashboardHealthStatus::Unhealthy,
                latency_ms: None,
                error: Some(error.to_string()),
            },
        }
    }

    async fn check_redis(&self) -> DashboardHealthData {
        let started = Instant::now();
        let result: Result<(), redis::RedisError> = async {
            let client = GLOBAL_PRIMARY_REDIS.read().await.clone().ok_or_else(|| {
                redis::RedisError::from((redis::ErrorKind::IoError, "Redis 未初始化"))
            })?;
            let mut connection = client.get_multiplexed_async_connection().await?;
            let _: String = redis::cmd("PING").query_async(&mut connection).await?;
            Ok(())
        }
        .await;

        match result {
            Ok(()) => DashboardHealthData {
                service_type: DashboardHealthServiceType::Redis,
                status: DashboardHealthStatus::Healthy,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: None,
            },
            Err(error) => DashboardHealthData {
                service_type: DashboardHealthServiceType::Redis,
                status: DashboardHealthStatus::Unhealthy,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: Some(error.to_string()),
            },
        }
    }

    async fn check_s3(&self) -> DashboardHealthData {
        let started = Instant::now();
        let bucket = global::get_config::<Config>()
            .await
            .and_then(|config| config.s3.as_ref().map(|s3| s3.bucket.clone()));
        let result = async {
            let client = GLOBAL_PRIMARY_S3
                .read()
                .await
                .clone()
                .ok_or_else(|| "S3 客户端未初始化".to_string())?;
            let bucket = bucket.ok_or_else(|| "S3 Bucket 未配置".to_string())?;
            client
                .head_bucket()
                .bucket(bucket)
                .send()
                .await
                .map(|_| ())
                .map_err(|error| error.to_string())
        }
        .await;

        match result {
            Ok(()) => DashboardHealthData {
                service_type: DashboardHealthServiceType::ObjectStorage,
                status: DashboardHealthStatus::Healthy,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: None,
            },
            Err(error) => DashboardHealthData {
                service_type: DashboardHealthServiceType::ObjectStorage,
                status: DashboardHealthStatus::Unhealthy,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: Some(error.to_string()),
            },
        }
    }

    async fn check_scheduler(
        &self,
        db: Option<&sea_orm::DatabaseConnection>,
    ) -> DashboardHealthData {
        let started = Instant::now();
        let Some(db) = db else {
            return DashboardHealthData {
                service_type: DashboardHealthServiceType::Scheduler,
                status: DashboardHealthStatus::Unhealthy,
                latency_ms: None,
                error: Some("PostgreSQL 未初始化".to_string()),
            };
        };

        match tb_scheduled_task_record::Entity::find()
            .order_by_desc(tb_scheduled_task_record::Column::StartedAt)
            .order_by_desc(tb_scheduled_task_record::Column::Id)
            .one(db)
            .await
        {
            Ok(Some(record)) if record.status == "success" => DashboardHealthData {
                service_type: DashboardHealthServiceType::Scheduler,
                status: DashboardHealthStatus::Healthy,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: None,
            },
            Ok(Some(record)) => DashboardHealthData {
                service_type: DashboardHealthServiceType::Scheduler,
                status: DashboardHealthStatus::Unhealthy,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: record
                    .error_message
                    .or_else(|| Some("最近一次任务执行失败".to_string())),
            },
            Ok(None) => DashboardHealthData {
                service_type: DashboardHealthServiceType::Scheduler,
                status: DashboardHealthStatus::Unknown,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: Some("暂无任务执行记录".to_string()),
            },
            Err(error) => DashboardHealthData {
                service_type: DashboardHealthServiceType::Scheduler,
                status: DashboardHealthStatus::Unhealthy,
                latency_ms: Some(started.elapsed().as_millis() as u64),
                error: Some(error.to_string()),
            },
        }
    }
}

#[async_trait]
impl DashboardRepositoryPort for DashboardRepositoryAdapter {
    async fn load_stats(&self, days: u32) -> Result<DashboardStatsData, DashboardError> {
        let db = db_helper::get_admin_db_connection().await?;
        let now = Utc::now().naive_utc();
        let business_now = Self::business_now(now);
        let today = business_now.date();
        let today_start_business = Self::date_time(today, NaiveTime::MIN);
        let today_start = Self::to_utc(today_start_business);
        let tomorrow_start = today_start + Duration::days(1);
        let month_start_business = Self::date_time(Self::first_day_of_month(today), NaiveTime::MIN);
        let next_month_start_business =
            Self::date_time(Self::first_day_of_next_month(today), NaiveTime::MIN);
        let month_start = Self::to_utc(month_start_business);
        let next_month_start = Self::to_utc(next_month_start_business);
        let range_start_business =
            today_start_business - Duration::days(i64::from(days.saturating_sub(1)));
        let range_start = Self::to_utc(range_start_business);

        let current_user_count = tb_user::Entity::find()
            .filter(tb_user::Column::DeletionCompletedAt.is_null())
            .count(db)
            .await?;
        let total_user_count = tb_user::Entity::find().count(db).await?;
        let admin_user_count = sys_user::Entity::find()
            .filter(sys_user::Column::Status.eq(Status::Enabled))
            .count(db)
            .await?;
        let user_created_today = tb_user::Entity::find()
            .filter(tb_user::Column::CreatedAt.gte(today_start))
            .filter(tb_user::Column::CreatedAt.lt(tomorrow_start))
            .count(db)
            .await?;
        let user_created_this_month = tb_user::Entity::find()
            .filter(tb_user::Column::CreatedAt.gte(month_start))
            .filter(tb_user::Column::CreatedAt.lt(next_month_start))
            .count(db)
            .await?;
        let logins_today = sys_login_log::Entity::find()
            .filter(sys_login_log::Column::LoginTime.gte(today_start))
            .filter(sys_login_log::Column::LoginTime.lt(tomorrow_start))
            .count(db)
            .await?;
        let total_logins = sys_login_log::Entity::find().count(db).await?;
        let task_failures_today = tb_scheduled_task_record::Entity::find()
            .filter(tb_scheduled_task_record::Column::StartedAt.gte(today_start))
            .filter(tb_scheduled_task_record::Column::StartedAt.lt(tomorrow_start))
            .filter(tb_scheduled_task_record::Column::Status.ne("success"))
            .count(db)
            .await?;

        let user_rows = self
            .daily_user_counts(db, range_start, tomorrow_start)
            .await?;
        let login_rows = self
            .daily_login_counts(db, range_start, tomorrow_start)
            .await?;

        // 趋势：逐日累计注册用户 + 当日新增注册 / 登录。
        let mut trend = Vec::with_capacity(days as usize);
        let before_range = tb_user::Entity::find()
            .filter(tb_user::Column::CreatedAt.lt(range_start))
            .count(db)
            .await?;
        let mut cumulative = before_range;
        for offset in 0..u64::from(days) {
            let Some(date) = range_start_business
                .date()
                .checked_add_days(Days::new(offset))
            else {
                break;
            };
            let users_created = user_rows
                .iter()
                .find(|row| row.day == date)
                .map_or(0, |row| row.value as u64);
            let logins = login_rows
                .iter()
                .find(|row| row.day == date)
                .map_or(0, |row| row.value as u64);
            cumulative += users_created;
            trend.push(DashboardTrendData {
                date,
                user_count: cumulative,
                users_created,
                logins,
            });
        }

        Ok(DashboardStatsData {
            current_user_count,
            user_created_today,
            user_created_this_month,
            total_user_count,
            admin_user_count,
            logins_today,
            total_logins,
            task_failures_today,
            trend,
        })
    }
    async fn check_health(&self) -> Vec<DashboardHealthData> {
        let db = db_helper::get_admin_db_connection().await.ok();
        let (s3, database, redis, scheduler) = tokio::join!(
            self.check_s3(),
            self.check_database(),
            self.check_redis(),
            self.check_scheduler(db)
        );
        vec![s3, database, redis, scheduler]
    }
}

#[derive(Clone, Default)]
pub struct RedisDashboardCacheAdapter;

impl RedisDashboardCacheAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl DashboardCachePort for RedisDashboardCacheAdapter {
    async fn get(&self, key: &str) -> Result<Option<String>, DashboardError> {
        let mut connection = redis_helper::get_redis_connection().await?;
        let value: Option<String> = connection.get(key).await?;
        Ok(value)
    }

    async fn set_ex(&self, key: &str, value: &str, ttl_seconds: u64) -> Result<(), DashboardError> {
        let mut connection = redis_helper::get_redis_connection().await?;
        connection
            .set_ex::<_, _, ()>(key, value, ttl_seconds)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, NaiveTime};

    use super::DashboardRepositoryAdapter;

    #[test]
    fn business_day_is_utc_plus_eight() {
        let utc = NaiveDate::from_ymd_opt(2026, 11, 11)
            .unwrap()
            .and_hms_opt(23, 30, 0)
            .unwrap();
        let business = DashboardRepositoryAdapter::business_now(utc);
        assert_eq!(
            business.date(),
            NaiveDate::from_ymd_opt(2026, 11, 12).unwrap()
        );

        let local_midnight = DashboardRepositoryAdapter::date_time(business.date(), NaiveTime::MIN);
        let utc_midnight = DashboardRepositoryAdapter::to_utc(local_midnight);
        assert_eq!(
            utc_midnight,
            NaiveDate::from_ymd_opt(2026, 11, 11)
                .unwrap()
                .and_hms_opt(16, 0, 0)
                .unwrap()
        );
    }

    #[test]
    fn month_boundaries_cross_year() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        assert_eq!(
            DashboardRepositoryAdapter::first_day_of_month(date),
            NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()
        );
        assert_eq!(
            DashboardRepositoryAdapter::first_day_of_next_month(date),
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
        );
    }
}
