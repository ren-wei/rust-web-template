//! 系统访问密钥服务单元测试
//!
//! 重点覆盖审计字段 `created_by`：库中落的是用户 ID，
//! 读取时通过用户目录端口批量解析成显示名称回填 `created_by_name`。

use std::collections::HashMap;

use chrono::Utc;
use server_core::web::page::{PageRequest, PaginatedData};
use server_model::entities::{
    sea_orm_active_enums::Status, sys_access_key::Model as SysAccessKeyModel,
};

use super::input::AccessKeyPageRequest;
use super::ports::MockSysAccessKeyRepositoryPort;
use super::service::{SysAccessKeyService, TAccessKeyService};
use crate::admin::helper::user_directory::MockUserDirectoryPort;

/// 构造 AccessKey 模型
fn access_key(id: i32, created_by: &str) -> SysAccessKeyModel {
    SysAccessKeyModel {
        id,
        domain: "built-in".to_string(),
        access_key_id: format!("AK{id}"),
        access_key_secret: format!("SK{id}"),
        status: Status::Enabled,
        description: None,
        created_at: Utc::now().naive_utc(),
        created_by: created_by.to_string(),
    }
}

/// 构造分页查询请求
fn page_request() -> AccessKeyPageRequest {
    AccessKeyPageRequest {
        page_details: PageRequest::default(),
        keywords: None,
    }
}

#[tokio::test]
async fn find_paginated_access_keys_fills_created_by_name_in_batch() {
    let mut access_key_repo = MockSysAccessKeyRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    access_key_repo
        .expect_find_paginated()
        .times(1)
        .returning(|_| {
            Ok(PaginatedData {
                current: 1,
                size: 10,
                total: 1,
                records: vec![access_key(1, "7")],
            })
        });
    user_directory
        .expect_find_display_names()
        .withf(|user_ids| user_ids == ["7".to_string()])
        .times(1)
        .returning(|_| Ok(HashMap::from([("7".to_string(), "admin".to_string())])));

    let service = SysAccessKeyService::new(Box::new(access_key_repo), Box::new(user_directory));
    let data = service
        .find_paginated_access_keys(page_request())
        .await
        .unwrap();

    assert_eq!(data.records[0].created_by, "7");
    assert_eq!(data.records[0].created_by_name.as_deref(), Some("admin"));
}
