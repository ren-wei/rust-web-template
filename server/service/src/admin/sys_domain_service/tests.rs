//! 系统域服务单元测试
//!
//! 重点覆盖审计字段 `created_by`：库中落的是用户 ID，
//! 读取时通过用户目录端口批量解析成显示名称回填 `created_by_name`。

use std::collections::HashMap;

use chrono::Utc;
use server_core::web::page::{PageRequest, PaginatedData};
use server_model::entities::{sea_orm_active_enums::Status, sys_domain::Model as SysDomainModel};

use super::errors::DomainError;
use super::input::{CreateDomainInput, DomainInput, DomainPageRequest, UpdateDomainInput};
use super::ports::MockSysDomainRepositoryPort;
use super::service::{SysDomainService, TDomainService};
use crate::admin::helper::user_directory::MockUserDirectoryPort;

/// 构造域模型
fn domain(id: i32, created_by: &str) -> SysDomainModel {
    SysDomainModel {
        id,
        code: format!("domain_{id}"),
        name: format!("域{id}"),
        description: None,
        status: Status::Enabled,
        created_at: Utc::now().naive_utc(),
        created_by: created_by.to_string(),
        updated_at: None,
        updated_by: None,
    }
}

/// 构造分页查询请求
fn page_request() -> DomainPageRequest {
    DomainPageRequest {
        page_details: PageRequest::default(),
        keywords: None,
    }
}

#[tokio::test]
async fn find_paginated_domains_fills_created_by_name_in_batch() {
    let mut domain_repo = MockSysDomainRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    domain_repo.expect_find_paginated().times(1).returning(|_| {
        Ok(PaginatedData {
            current: 1,
            size: 10,
            total: 2,
            records: vec![domain(1, "7"), domain(2, "-1")],
        })
    });
    user_directory
        .expect_find_display_names()
        .withf(|user_ids| user_ids == ["7".to_string(), "-1".to_string()])
        .times(1)
        .returning(|_| Ok(HashMap::from([("7".to_string(), "admin".to_string())])));

    let service = SysDomainService::new(Box::new(domain_repo), Box::new(user_directory));
    let data = service
        .find_paginated_domains(page_request())
        .await
        .unwrap();

    assert_eq!(data.records[0].created_by, "7");
    assert_eq!(data.records[0].created_by_name.as_deref(), Some("admin"));
    // 系统写入的审计值不是用户 ID，解析不到名称
    assert_eq!(data.records[1].created_by, "-1");
    assert_eq!(data.records[1].created_by_name, None);
}

#[tokio::test]
async fn write_operations_are_rejected_on_single_domain() {
    let service = SysDomainService::new(
        Box::new(MockSysDomainRepositoryPort::new()),
        Box::new(MockUserDirectoryPort::new()),
    );

    let created = service
        .create_domain(
            CreateDomainInput {
                code: "test".to_string(),
                name: "测试域".to_string(),
                description: None,
            },
            "7",
        )
        .await;
    assert!(matches!(created, Err(DomainError::SingleDomainOnly)));

    let updated = service
        .update_domain(UpdateDomainInput {
            id: "2".to_string(),
            domain: DomainInput {
                code: "inner".to_string(),
                name: "内部".to_string(),
                description: None,
            },
        })
        .await;
    assert!(matches!(updated, Err(DomainError::SingleDomainOnly)));

    let deleted = service.delete_domain("2").await;
    assert!(matches!(deleted, Err(DomainError::SingleDomainOnly)));
}
