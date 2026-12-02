//! 系统配置管理服务单元测试
//!
//! 覆盖白名单拒绝与默认值回落（带库的读写由集成测试覆盖）。
//! 模板不带任何业务配置项：新增 `CONFIG_SPECS` 条目后在这里补对应的
//! 取值校验用例。

use super::errors::SystemConfigError;
use super::service::SystemConfigService;

#[test]
fn whitelist_rejects_unknown_keys() {
    for key in [
        "order.discount_rate",
        "storage.quota_gb",
        "notify.email_cc",
        "feature.flag",
        "",
    ] {
        assert!(
            matches!(
                SystemConfigService::spec_of(key),
                Err(SystemConfigError::UnknownConfigKey(_))
            ),
            "{key} 不在白名单里，应被拒绝"
        );
    }
}

#[test]
fn default_text_of_empty_whitelist_is_unused() {
    // 白名单为空时 spec_of 对任意键都返回 UnknownConfigKey；
    // 该用例锁定“模板不带业务配置”这一起点。
    assert!(SystemConfigService::spec_of("any.key").is_err());
}
