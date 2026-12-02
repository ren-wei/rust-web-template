//! 系统角色服务单元测试
//!
//! 重点覆盖审计字段 `created_by`：库中落的是用户 ID，
//! 读取时通过用户目录端口批量解析成显示名称回填 `created_by_name`。

use std::collections::HashMap;

use chrono::Utc;
use mockall::predicate::eq;
use server_core::web::page::{PageRequest, PaginatedData};
use server_model::entities::{sea_orm_active_enums::Status, sys_role::Model as SysRoleModel};

use super::input::{CreateRoleInput, RolePageRequest};
use super::output::RoleOutput;
use super::ports::MockSysRoleRepositoryPort;
use super::service::{SysRoleService, TRoleService};
use crate::admin::helper::user_directory::MockUserDirectoryPort;

/// 构造角色模型
fn role(id: i32, created_by: &str) -> SysRoleModel {
    SysRoleModel {
        id,
        code: format!("ROLE_{id}"),
        name: format!("角色{id}"),
        description: None,
        pid: "0".to_string(),
        status: Status::Enabled,
        created_at: Utc::now().naive_utc(),
        created_by: created_by.to_string(),
        updated_at: None,
        updated_by: None,
    }
}

/// 构造分页查询请求
fn page_request() -> RolePageRequest {
    RolePageRequest {
        page_details: PageRequest::default(),
        keywords: None,
    }
}

/// 构造创建角色输入
fn create_input(code: &str) -> CreateRoleInput {
    CreateRoleInput {
        pid: "0".to_string(),
        code: code.to_string(),
        name: "测试角色".to_string(),
        status: Status::Enabled,
        description: None,
    }
}

/// 显示名称映射
fn names(entries: &[(&str, &str)]) -> HashMap<String, String> {
    entries
        .iter()
        .map(|(id, name)| (id.to_string(), name.to_string()))
        .collect()
}

#[test]
fn role_output_keeps_entity_fields_and_adds_creator_name() {
    let output = RoleOutput::from(role(1, "7")).with_created_by_name(Some("admin".to_string()));
    let json = serde_json::to_value(&output).unwrap();

    // 实体字段经 flatten 后保持原样，前端列表只多一个 created_by_name
    assert_eq!(json["id"], 1);
    assert_eq!(json["code"], "ROLE_1");
    assert_eq!(json["created_by"], "7");
    assert_eq!(json["created_by_name"], "admin");
}

#[tokio::test]
async fn find_paginated_roles_fills_created_by_name_in_batch() {
    let mut role_repo = MockSysRoleRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    role_repo.expect_find_paginated().times(1).returning(|_| {
        Ok(PaginatedData {
            current: 1,
            size: 10,
            total: 2,
            records: vec![role(1, "7"), role(2, "9")],
        })
    });
    user_directory
        .expect_find_display_names()
        .withf(|user_ids| user_ids == ["7".to_string(), "9".to_string()])
        .times(1)
        .returning(|_| Ok(names(&[("7", "admin"), ("9", "ops")])));

    let service = SysRoleService::new(Box::new(role_repo), Box::new(user_directory));
    let data = service.find_paginated_roles(page_request()).await.unwrap();

    assert_eq!(data.records.len(), 2);
    assert_eq!(data.records[0].created_by, "7");
    assert_eq!(data.records[0].created_by_name.as_deref(), Some("admin"));
    assert_eq!(data.records[1].created_by_name.as_deref(), Some("ops"));
}

#[tokio::test]
async fn created_by_name_stays_none_for_unregistered_id() {
    let mut role_repo = MockSysRoleRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    // 系统写入的审计值是 `-1`，不是用户 ID，解析结果为空
    role_repo.expect_find_paginated().times(1).returning(|_| {
        Ok(PaginatedData {
            current: 1,
            size: 10,
            total: 1,
            records: vec![role(1, "-1")],
        })
    });
    user_directory
        .expect_find_display_names()
        .times(1)
        .returning(|_| Ok(HashMap::new()));

    let service = SysRoleService::new(Box::new(role_repo), Box::new(user_directory));
    let data = service.find_paginated_roles(page_request()).await.unwrap();

    assert_eq!(data.records[0].created_by, "-1");
    assert_eq!(data.records[0].created_by_name, None);
}

#[tokio::test]
async fn create_role_persists_operator_id_and_resolves_name() {
    let mut role_repo = MockSysRoleRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    role_repo
        .expect_exists_by_code()
        .with(eq("ROLE_TEST"), eq(None::<i32>))
        .times(1)
        .returning(|_, _| Ok(false));
    role_repo
        .expect_create()
        .times(1)
        .withf(|input, operator_id| input.code == "ROLE_TEST" && operator_id == "7")
        .returning(|_, operator_id| Ok(role(1, operator_id)));
    user_directory
        .expect_find_display_names()
        .withf(|user_ids| user_ids == ["7".to_string()])
        .times(1)
        .returning(|_| Ok(names(&[("7", "admin")])));

    let service = SysRoleService::new(Box::new(role_repo), Box::new(user_directory));
    let output = service
        .create_role(create_input("ROLE_TEST"), "7")
        .await
        .unwrap();

    assert_eq!(output.created_by, "7");
    assert_eq!(output.created_by_name.as_deref(), Some("admin"));
}
