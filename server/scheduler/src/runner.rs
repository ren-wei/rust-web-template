use std::sync::Arc;
use std::time::Instant;

use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{ConnectionTrait, DatabaseTransaction, Statement, TransactionTrait};
use serde_json::Value;
use server_global::{project_error, project_info};
use server_service::admin::{
    ScheduledTaskRecordService, TScheduledTaskRecordService,
    create_default_scheduled_task_record_service,
};
use server_service::db_helper;
use tokio_cron_scheduler::{Job, JobScheduler};

pub type SchedulerError = Box<dyn std::error::Error + Send + Sync>;

/// 一轮任务执行的结果分类：runner 只为「有影响」的执行写记录。
#[derive(Debug, Clone)]
pub enum TaskOutcome {
    /// 本轮产生了实际影响（数据变动 / 异常处理），指标随执行记录落库
    Impacted(Value),
    /// 本轮空转（没有可处理对象），不落记录、不打日志
    Noop,
}

impl TaskOutcome {
    #[allow(dead_code)]
    pub fn impacted(metrics: Value) -> Self {
        Self::Impacted(metrics)
    }

    /// 由指标对象推断结果：空对象或所有数值全为 0 视为空转。
    /// 指标里只放动作计数（checked 类扫描量也算）；上下文/仪表盘量
    /// （如队列深度）不适用此推断，应由任务显式返回 `TaskOutcome`。
    pub fn from_metrics(metrics: Value) -> Self {
        let idle = match &metrics {
            Value::Object(map) => map.values().all(is_zero_number),
            Value::Null => true,
            _ => false,
        };
        if idle {
            Self::Noop
        } else {
            Self::Impacted(metrics)
        }
    }
}

fn is_zero_number(value: &Value) -> bool {
    match value {
        Value::Number(number) => {
            if let Some(i) = number.as_i64() {
                return i == 0;
            }
            if let Some(u) = number.as_u64() {
                return u == 0;
            }
            number.as_f64().is_some_and(|f| f == 0.0)
        },
        Value::Null => true,
        _ => false,
    }
}

#[async_trait]
pub trait ScheduledJob: Send + Sync {
    fn name(&self) -> &'static str;
    fn cron(&self) -> &'static str;
    fn lock_id(&self) -> i64;

    /// 执行任务并返回本轮结果：有影响时携带统计指标（JSON 对象，如
    /// `{"rows_cleaned": 10}`），由 runner 写入执行记录的 `metrics` 列；
    /// 空转返回 `TaskOutcome::Noop`，不落记录也不打日志。
    async fn run(&self) -> Result<TaskOutcome, SchedulerError>;
}

pub async fn start(jobs: Vec<Arc<dyn ScheduledJob>>) -> Result<JobScheduler, SchedulerError> {
    let mut scheduler = JobScheduler::new().await?;
    scheduler.init().await?;
    let record_service = Arc::new(create_default_scheduled_task_record_service());

    for job in jobs {
        let name = job.name();
        let cron = job.cron();
        let scheduled_job = Arc::clone(&job);
        let record_service = Arc::clone(&record_service);

        scheduler
            .add(Job::new_async(cron, move |_uuid, _lock| {
                let scheduled_job = Arc::clone(&scheduled_job);
                let record_service = Arc::clone(&record_service);
                Box::pin(async move {
                    run_job_with_lock(scheduled_job, record_service).await;
                })
            })?)
            .await?;

        project_info!("Scheduled task registered: name={}, cron={}", name, cron);
    }

    scheduler.start().await?;
    project_info!("Scheduler started");

    Ok(scheduler)
}

async fn run_job_with_lock(
    job: Arc<dyn ScheduledJob>,
    record_service: Arc<ScheduledTaskRecordService>,
) {
    let job_name = job.name();

    let result = async {
        let db = db_helper::get_admin_db_connection().await?;
        let lock_txn = db.begin().await?;

        if !try_advisory_xact_lock(&lock_txn, job.lock_id()).await? {
            project_info!(
                "Scheduled task already running on another instance, skipping this run: name={}",
                job_name
            );
            lock_txn.rollback().await?;
            return Ok(None);
        }

        let started_at = Instant::now();
        let started_at_datetime = Utc::now().naive_utc();
        let job_result = job.run().await;
        let completed_at_datetime = Utc::now().naive_utc();
        let duration_ms = started_at.elapsed().as_millis() as i64;
        lock_txn.commit().await?;

        Ok::<_, SchedulerError>(Some((
            started_at_datetime,
            completed_at_datetime,
            duration_ms,
            job_result,
        )))
    }
    .await;

    match result {
        Ok(None) => {},
        Ok(Some((started_at, completed_at, duration_ms, Ok(TaskOutcome::Impacted(metrics))))) => {
            record_execution(
                &record_service,
                job_name,
                started_at,
                completed_at,
                duration_ms,
                "success",
                None,
                Some(metrics),
            )
            .await;
        },
        // 空转轮次：没有影响任何数据，不落记录也不打日志
        Ok(Some((_, _, _, Ok(TaskOutcome::Noop)))) => {},
        Ok(Some((started_at, completed_at, duration_ms, Err(err)))) => {
            project_error!(
                "Scheduled task failed: name={}, elapsed_ms={}, error={}",
                job_name,
                duration_ms,
                err
            );
            record_execution(
                &record_service,
                job_name,
                started_at,
                completed_at,
                duration_ms,
                "failed",
                Some(err.to_string()),
                None,
            )
            .await;
        },
        Err(err) => {
            project_error!("Scheduled task failed: name={}, error={}", job_name, err);
        },
    }
}

#[allow(clippy::too_many_arguments)]
async fn record_execution(
    record_service: &ScheduledTaskRecordService,
    task_name: &str,
    started_at: chrono::NaiveDateTime,
    completed_at: chrono::NaiveDateTime,
    duration_ms: i64,
    status: &str,
    error_message: Option<String>,
    metrics: Option<Value>,
) {
    if let Err(err) = record_service
        .record_execution(
            task_name,
            started_at,
            completed_at,
            duration_ms,
            status,
            error_message,
            metrics,
        )
        .await
    {
        project_error!(
            "Failed to save scheduled task record: name={}, error={}",
            task_name,
            err
        );
    }
}

async fn try_advisory_xact_lock(
    txn: &DatabaseTransaction,
    lock_id: i64,
) -> Result<bool, sea_orm::DbErr> {
    let stmt = Statement::from_sql_and_values(
        sea_orm::DatabaseBackend::Postgres,
        "SELECT pg_try_advisory_xact_lock($1) AS locked",
        vec![lock_id.into()],
    );

    let row = txn.query_one(stmt).await?.ok_or_else(|| {
        sea_orm::DbErr::Custom("pg_try_advisory_xact_lock returned no row".to_string())
    })?;

    row.try_get("", "locked")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::TaskOutcome;

    #[test]
    fn empty_or_null_metrics_are_noop() {
        assert!(matches!(
            TaskOutcome::from_metrics(json!({})),
            TaskOutcome::Noop
        ));
        assert!(matches!(
            TaskOutcome::from_metrics(json!(null)),
            TaskOutcome::Noop
        ));
    }

    #[test]
    fn all_zero_counters_are_noop() {
        let outcome = TaskOutcome::from_metrics(json!({
            "users_checked": 0,
            "users_anonymized": 0,
            "tokens_revoked": 0,
        }));
        assert!(matches!(outcome, TaskOutcome::Noop));
    }

    #[test]
    fn any_nonzero_counter_is_impacted() {
        let outcome = TaskOutcome::from_metrics(json!({
            "expired_checked": 0,
            "objects_deleted": 3,
        }));
        match outcome {
            TaskOutcome::Impacted(metrics) => {
                assert_eq!(metrics["objects_deleted"], serde_json::json!(3));
            },
            TaskOutcome::Noop => panic!("expected impacted"),
        }
    }

    #[test]
    fn non_numeric_fields_count_as_impact() {
        let outcome = TaskOutcome::from_metrics(json!({ "snapshot_date": "2026-11-29" }));
        assert!(matches!(outcome, TaskOutcome::Impacted(_)));
    }
}
