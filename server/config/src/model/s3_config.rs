use serde::Deserialize;

/// S3 配置
///
/// 单实例配置通过通用配置加载器读取。由于字段名中的下划线使用双下划线分隔，
/// 环境变量格式如下：
/// - APP__S3__REGION: S3 区域
/// - APP__S3__ACCESS_KEY_ID: S3 访问密钥ID
/// - APP__S3__SECRET_ACCESS_KEY: S3 秘密访问密钥
/// - APP__S3__ENDPOINT: S3 端点URL
/// - APP__S3__BUCKET: S3 Bucket名称
/// - APP__S3__CDN_ENDPOINT: 下载加速域名（必填）
/// - APP__S3__CDN_AUTH__AUTH_TYPE: CDN URL 鉴权类型（必填，a/b/c/f）
/// - APP__S3__CDN_AUTH__KEY: CDN URL 鉴权主/备 KEY（必填）
/// - APP__S3__CDN_AUTH__URL_EXPIRE_SECONDS: CDN 控制台「鉴权URL有效时长」（秒）
#[derive(Debug, Clone, Deserialize)]
pub struct S3Config {
    /// S3 区域
    /// 环境变量: APP__S3__REGION
    pub region: String,

    /// S3 访问密钥ID
    /// 环境变量: APP__S3__ACCESS_KEY_ID
    pub access_key_id: String,

    /// S3 秘密访问密钥
    /// 环境变量: APP__S3__SECRET_ACCESS_KEY
    pub secret_access_key: String,

    /// S3 端点URL
    /// 环境变量: APP__S3__ENDPOINT
    pub endpoint: String,

    /// S3 Bucket名称
    /// 环境变量: APP__S3__BUCKET
    pub bucket: String,

    /// 下载加速域名（含协议），如 `https://resource.example.com`
    ///
    /// 下载默认走 CDN；北京时间 00:00-07:00 时改走 OSS 直下。
    /// 需要强制回源的对象（如私有素材）始终走 OSS 预签名，上传分片始终直连 OSS。
    /// 单实例部署启动时会校验该字段与 `cdn_auth`，缺失或无效将拒绝启动。
    /// 环境变量: APP__S3__CDN_ENDPOINT
    pub cdn_endpoint: Option<String>,

    /// CDN URL 鉴权（`auth_key`）配置；CDN 链路不再带 OSS 签名，闲时直下则使用 OSS 预签名
    ///
    /// 必须与 `cdn_endpoint` 同时配置，且鉴权类型/密钥要和 CDN 控制台里的一致。
    /// 环境变量: APP__S3__CDN_AUTH__AUTH_TYPE / APP__S3__CDN_AUTH__KEY
    pub cdn_auth: Option<CdnAuthConfig>,
}

impl S3Config {
    /// 校验下载所需的 CDN 配置。
    ///
    /// `S3Config` 也被多实例 S3 池复用，那里不需要 CDN；因此字段仍保持可选，
    /// 只在主实例初始化与下载/上传配置适配时调用本方法，确保线上不会静默直连 OSS。
    pub fn validate_cdn(&self) -> Result<(), String> {
        let endpoint = self.cdn_endpoint.as_deref().map(str::trim).unwrap_or("");
        if endpoint.is_empty() {
            return Err("s3.cdn_endpoint is required for file downloads".to_string());
        }
        if !endpoint.starts_with("http://") && !endpoint.starts_with("https://") {
            return Err(format!(
                "s3.cdn_endpoint must include http:// or https://, got {endpoint}"
            ));
        }

        let auth = self
            .cdn_auth
            .as_ref()
            .ok_or_else(|| "s3.cdn_auth is required for file downloads".to_string())?;
        if !matches!(
            auth.auth_type.trim().to_ascii_lowercase().as_str(),
            "a" | "b" | "c" | "f"
        ) {
            return Err(format!(
                "s3.cdn_auth.auth_type must be one of a/b/c/f, got {}",
                auth.auth_type
            ));
        }
        if auth.key.trim().is_empty() {
            return Err("s3.cdn_auth.key must not be empty".to_string());
        }
        if auth.url_expire_seconds == 0 {
            return Err("s3.cdn_auth.url_expire_seconds must be greater than 0".to_string());
        }

        Ok(())
    }
}

/// CDN URL 鉴权配置
///
/// 对应 CDN 控制台「访问控制 → URL 鉴权」，字段取值见
/// `docs/src/operations/oss-cdn.md`（有效期在控制台配，代码里没有对应开关）。
#[derive(Debug, Clone, Deserialize)]
pub struct CdnAuthConfig {
    /// 鉴权类型：`a` / `b` / `c` / `f`，与 CDN 控制台选的类型一一对应
    pub auth_type: String,

    /// 主 KEY（或备 KEY），6~128 位大小写字母与数字
    pub key: String,

    /// CDN 控制台「鉴权URL有效时长」（秒）
    ///
    /// 配置值必须与 CDN 控制台一致；URL 里只有生成时间，实际过期由 CDN 执行。
    /// 环境变量: APP__S3__CDN_AUTH__URL_EXPIRE_SECONDS
    pub url_expire_seconds: u64,
}

/// S3 实例配置
///
/// 多实例配置由专用解析器读取，使用单下划线连接各部分：
/// - APP_S3_INSTANCES_0_NAME: 第一个实例名称
/// - APP_S3_INSTANCES_0_S3_REGION: 第一个实例区域
/// - APP_S3_INSTANCES_0_S3_ACCESS_KEY_ID: 第一个实例访问密钥ID
/// - APP_S3_INSTANCES_0_S3_SECRET_ACCESS_KEY: 第一个实例秘密访问密钥
/// - APP_S3_INSTANCES_0_S3_ENDPOINT: 第一个实例端点URL
/// - APP_S3_INSTANCES_0_S3_BUCKET: 第一个实例 Bucket名称
///
/// 以上六个变量必须同时存在，否则该实例不会被解析。
/// 以此类推...
#[derive(Debug, Clone, Deserialize)]
pub struct S3InstancesConfig {
    /// 实例名称
    pub name: String,

    /// S3 配置
    pub s3: S3Config,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(endpoint: Option<&str>, auth: Option<CdnAuthConfig>) -> S3Config {
        S3Config {
            region: "cn-hangzhou".to_string(),
            access_key_id: "access-key".to_string(),
            secret_access_key: "secret-key".to_string(),
            endpoint: "https://oss-cn-hangzhou.aliyuncs.com".to_string(),
            bucket: "test-bucket".to_string(),
            cdn_endpoint: endpoint.map(str::to_string),
            cdn_auth: auth,
        }
    }

    fn auth() -> CdnAuthConfig {
        CdnAuthConfig {
            auth_type: "a".to_string(),
            key: "test-cdn-key".to_string(),
            url_expire_seconds: 60,
        }
    }

    #[test]
    fn accepts_complete_cdn_config() {
        assert!(
            config(Some("https://resource.example.com"), Some(auth()))
                .validate_cdn()
                .is_ok()
        );
    }

    #[test]
    fn rejects_missing_or_invalid_cdn_config() {
        assert!(config(None, Some(auth())).validate_cdn().is_err());
        assert!(config(Some("  "), Some(auth())).validate_cdn().is_err());
        assert!(
            config(Some("resource.example.com"), Some(auth()))
                .validate_cdn()
                .is_err()
        );
        assert!(
            config(Some("https://resource.example.com"), None)
                .validate_cdn()
                .is_err()
        );

        let mut bad_type = auth();
        bad_type.auth_type = "z".to_string();
        assert!(
            config(Some("https://resource.example.com"), Some(bad_type))
                .validate_cdn()
                .is_err()
        );

        let mut empty_key = auth();
        empty_key.key = "  ".to_string();
        assert!(
            config(Some("https://resource.example.com"), Some(empty_key))
                .validate_cdn()
                .is_err()
        );

        let mut zero_expiry = auth();
        zero_expiry.url_expire_seconds = 0;
        assert!(
            config(Some("https://resource.example.com"), Some(zero_expiry))
                .validate_cdn()
                .is_err()
        );
    }
}
