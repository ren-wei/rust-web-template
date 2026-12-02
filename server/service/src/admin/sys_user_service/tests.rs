//! 系统用户服务单元测试
//!
//! 覆盖审计字段 `created_by`（库中落的是用户 ID，读取时批量解析成显示名称）、
//! 单域约束（账号只能归属内置域）与角色绑定（校验、去重、覆盖与读取回填）。

use std::collections::HashMap;

use chrono::Utc;
use mockall::predicate::eq;
use server_core::web::page::{PageRequest, PaginatedData};
use server_model::entities::{
    sea_orm_active_enums::Status, sys_role::Model as SysRoleModel, sys_user::Model as SysUserModel,
};

use super::errors::UserError;
use super::input::{SysUserInput, SysUserPageRequest, UpdateSysUserInput};
use super::output::UserWithoutPassword;
use super::ports::MockSysUserRepositoryPort;
use super::service::{SysUserService, TUserService};
use crate::admin::helper::user_directory::MockUserDirectoryPort;

/// 构造用户模型
fn user(id: i32, username: &str, created_by: &str) -> SysUserModel {
    SysUserModel {
        id,
        username: username.to_string(),
        password: String::new(),
        domain: "built-in".to_string(),
        built_in: false,
        avatar: None,
        email: None,
        phone_number: None,
        nick_name: format!("{username}的昵称"),
        status: Status::Enabled,
        created_at: Utc::now().naive_utc(),
        created_by: created_by.to_string(),
        updated_at: None,
        updated_by: None,
    }
}

/// 构造角色模型
fn role(id: i32, code: &str, name: &str) -> SysRoleModel {
    SysRoleModel {
        id,
        code: code.to_string(),
        name: name.to_string(),
        description: None,
        pid: "0".to_string(),
        status: Status::Enabled,
        created_at: Utc::now().naive_utc(),
        created_by: "-1".to_string(),
        updated_at: None,
        updated_by: None,
    }
}

/// 构造用户输入，默认归属内置域
fn user_input(domain: &str, role_ids: Option<Vec<i32>>) -> SysUserInput {
    SysUserInput {
        domain: domain.to_string(),
        username: "alice".to_string(),
        password: "secret123".to_string(),
        nick_name: "艾丽丝".to_string(),
        avatar: None,
        email: None,
        phone_number: None,
        status: Status::Enabled,
        role_ids,
    }
}

/// 构造分页查询请求
fn page_request() -> SysUserPageRequest {
    SysUserPageRequest {
        page_details: PageRequest::default(),
        keywords: None,
    }
}

/// 构造服务：不做任何数据库调用
fn service_without_calls() -> SysUserService {
    SysUserService::new(
        Box::new(MockSysUserRepositoryPort::new()),
        Box::new(MockUserDirectoryPort::new()),
    )
}

#[test]
fn user_output_serializes_created_by_name_in_camel_case() {
    let output = UserWithoutPassword::from(user(1, "alice", "7"))
        .with_created_by_name(Some("admin".to_string()));
    let json = serde_json::to_value(&output).unwrap();

    assert_eq!(json["createdBy"], "7");
    assert_eq!(json["createdByName"], "admin");
}

#[tokio::test]
async fn find_paginated_users_fills_created_by_name_and_roles_in_batch() {
    let mut user_repo = MockSysUserRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    user_repo.expect_find_paginated().times(1).returning(|_| {
        Ok(PaginatedData {
            current: 1,
            size: 10,
            total: 1,
            records: vec![user(1, "alice", "7")],
        })
    });
    user_repo
        .expect_find_roles_by_user_ids()
        .withf(|user_ids| user_ids == [1])
        .times(1)
        .returning(|_| Ok(HashMap::from([(1, vec![role(3, "ROLE_USER", "用户")])])));
    user_directory
        .expect_find_display_names()
        .withf(|user_ids| user_ids == ["7".to_string()])
        .times(1)
        .returning(|_| Ok(HashMap::from([("7".to_string(), "admin".to_string())])));

    let service = SysUserService::new(Box::new(user_repo), Box::new(user_directory));
    let data = service.find_paginated_users(page_request()).await.unwrap();

    assert_eq!(data.records[0].created_by, "7");
    assert_eq!(data.records[0].created_by_name.as_deref(), Some("admin"));
    assert_eq!(data.records[0].username, "alice");
    assert_eq!(data.records[0].roles.len(), 1);
    assert_eq!(data.records[0].roles[0].code, "ROLE_USER");
    assert_eq!(data.records[0].roles[0].name, "用户");
}

#[tokio::test]
async fn create_user_persists_operator_id_and_dedups_roles() {
    let mut user_repo = MockSysUserRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    user_repo
        .expect_exists_by_username()
        .with(eq("alice"))
        .times(1)
        .returning(|_| Ok(false));
    user_repo
        .expect_find_roles_by_ids()
        .withf(|role_ids| role_ids == [1, 2])
        .times(1)
        .returning(|_| {
            Ok(vec![
                role(1, "ROLE_SUPER", "超级管理员"),
                role(2, "ROLE_ADMIN", "管理员"),
            ])
        });
    user_repo
        .expect_create()
        .times(1)
        .withf(|input, operator_id| {
            input.username == "alice" && operator_id == "7" && input.role_ids == Some(vec![1, 2])
        })
        .returning(|_, operator_id| Ok(user(1, "alice", operator_id)));
    user_repo
        .expect_find_roles_by_user_ids()
        .withf(|user_ids| user_ids == [1])
        .times(1)
        .returning(|_| {
            Ok(HashMap::from([(
                1,
                vec![
                    role(1, "ROLE_SUPER", "超级管理员"),
                    role(2, "ROLE_ADMIN", "管理员"),
                ],
            )]))
        });
    user_directory
        .expect_find_display_names()
        .withf(|user_ids| user_ids == ["7".to_string()])
        .times(1)
        .returning(|_| Ok(HashMap::from([("7".to_string(), "admin".to_string())])));

    let service = SysUserService::new(Box::new(user_repo), Box::new(user_directory));
    let output = service
        .create_user(user_input("built-in", Some(vec![1, 1, 2])), "7")
        .await
        .unwrap();

    assert_eq!(output.created_by, "7");
    assert_eq!(output.created_by_name.as_deref(), Some("admin"));
    assert_eq!(output.roles.len(), 2);
    assert_eq!(output.roles[0].code, "ROLE_SUPER");
}

#[tokio::test]
async fn create_user_rejects_non_built_in_domain() {
    let service = service_without_calls();

    let err = service
        .create_user(user_input("inner", None), "7")
        .await
        .unwrap_err();

    assert!(matches!(err, UserError::DomainNotAllowed));
}

#[tokio::test]
async fn create_user_rejects_unknown_role() {
    let mut user_repo = MockSysUserRepositoryPort::new();
    user_repo
        .expect_exists_by_username()
        .times(1)
        .returning(|_| Ok(false));
    user_repo
        .expect_find_roles_by_ids()
        .withf(|role_ids| role_ids == [9])
        .times(1)
        .returning(|_| Ok(vec![]));

    let service = SysUserService::new(Box::new(user_repo), Box::new(MockUserDirectoryPort::new()));
    let err = service
        .create_user(user_input("built-in", Some(vec![9])), "7")
        .await
        .unwrap_err();

    assert!(matches!(err, UserError::RoleNotFound));
}

#[tokio::test]
async fn update_user_clears_roles_with_empty_array() {
    let mut user_repo = MockSysUserRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();

    user_repo
        .expect_find_by_id()
        .times(1)
        .returning(|_| Ok(Some(user(1, "alice", "7"))));
    user_repo
        .expect_update()
        .times(1)
        .withf(|id, input| *id == 1 && input.user.role_ids == Some(vec![]))
        .returning(|_, _| Ok(user(1, "alice", "7")));
    user_repo
        .expect_find_roles_by_user_ids()
        .times(1)
        .returning(|_| Ok(HashMap::new()));
    user_directory
        .expect_find_display_names()
        .times(1)
        .returning(|_| Ok(HashMap::from([("7".to_string(), "admin".to_string())])));

    let service = SysUserService::new(Box::new(user_repo), Box::new(user_directory));
    let output = service
        .update_user(UpdateSysUserInput {
            id: "1".to_string(),
            user: user_input("built-in", Some(vec![])),
        })
        .await
        .unwrap();

    assert!(output.roles.is_empty());
}

#[tokio::test]
async fn update_user_keeps_roles_when_field_is_absent() {
    let mut user_repo = MockSysUserRepositoryPort::new();
    let mut user_directory = MockUserDirectoryPort::new();
    user_repo
        .expect_find_by_id()
        .times(1)
        .returning(|_| Ok(Some(user(1, "alice", "7"))));
    user_repo
        .expect_update()
        .times(1)
        .withf(|_, input| input.user.role_ids.is_none())
        .returning(|_, _| Ok(user(1, "alice", "7")));
    user_repo
        .expect_find_roles_by_user_ids()
        .times(1)
        .returning(|_| Ok(HashMap::from([(1, vec![role(3, "ROLE_USER", "用户")])])));
    user_directory
        .expect_find_display_names()
        .times(1)
        .returning(|_| Ok(HashMap::new()));

    let service = SysUserService::new(Box::new(user_repo), Box::new(user_directory));
    let output = service
        .update_user(UpdateSysUserInput {
            id: "1".to_string(),
            user: user_input("built-in", None),
        })
        .await
        .unwrap();

    assert_eq!(output.roles.len(), 1);
}

#[tokio::test]
async fn delete_user_rejects_built_in_account() {
    let mut user_repo = MockSysUserRepositoryPort::new();
    let mut built_in_user = user(1, "root", "-1");
    built_in_user.built_in = true;
    user_repo
        .expect_find_by_id()
        .times(1)
        .returning(move |_| Ok(Some(built_in_user.clone())));

    let service = SysUserService::new(Box::new(user_repo), Box::new(MockUserDirectoryPort::new()));
    let err = service.delete_user("1").await.unwrap_err();

    assert!(matches!(err, UserError::BuiltInUserNotAllowed));
}
