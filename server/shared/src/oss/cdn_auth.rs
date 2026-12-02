//! 阿里云 CDN URL 鉴权（`auth_key`）
//!
//! 公式与示例取自阿里云文档「鉴权方式 A/B/C/F 说明」，单测直接复用文档里的示例值。
//!
//! 有效期：URL 里只带**生成时间**，真正的过期时间 = 生成时间 + CDN 控制台的「鉴权URL有效时长」，
//! 所以有效期在 CDN 侧配置，必须与 `s3.cdn_auth.url_expire_seconds` 对齐（见 ops 文档）。
//!
//! 缓存：CDN 校验通过后会**去掉鉴权参数**再还原成原始 URL 计算缓存 key，
//! 所以同一对象重新签发（换时间戳/换签名）依然命中同一份缓存——这正是相对 OSS 预签名 URL 的好处。
//!
//! 文件名依赖 `response-content-disposition` 透传给 OSS；方式 F 官方不支持「带参数的 URL」，
//! 因此实际选择类型时建议用 A/B/C。

use chrono::{DateTime, Duration, Utc};
use md5::{Digest, Md5};
use ulid::Ulid;

use super::errors::OssError;

/// UTC+8 偏移（鉴权方式 B 的时间戳固定用这个时区）
const CHINA_OFFSET_HOURS: i64 = 8;

/// 鉴权方式，必须与 CDN 控制台「访问控制 → URL 鉴权 → 鉴权类型」一致
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdnAuthType {
    /// `<FileName>?auth_key=<timestamp>-<rand>-<uid>-<md5>`
    A,
    /// `/<timestamp>/<md5>/<FileName>`，timestamp 为 UTC+8 的 `YYYYMMDDHHMM`
    B,
    /// `/<md5>/<timestamp>/<FileName>`，timestamp 为十六进制
    C,
    /// `<FileName>?sign=<md5>&time=<timestamp>`，timestamp 为十进制
    F,
}

impl CdnAuthType {
    /// 解析控制台里的类型字母；不支持的类型返回 `None`
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "a" => Some(Self::A),
            "b" => Some(Self::B),
            "c" => Some(Self::C),
            "f" => Some(Self::F),
            _ => None,
        }
    }
}

/// CDN URL 鉴权配置
#[derive(Debug, Clone)]
pub struct CdnAuth {
    auth_type: CdnAuthType,
    key: String,
}

impl CdnAuth {
    /// 创建鉴权配置；类型不认识或密钥为空都返回错误
    pub fn new(auth_type: &str, key: String) -> Result<Self, OssError> {
        let auth_type = CdnAuthType::parse(auth_type)
            .ok_or_else(|| OssError::InvalidCdnAuth(format!("不支持的鉴权类型: {auth_type}")))?;

        if key.trim().is_empty() {
            return Err(OssError::InvalidCdnAuth("鉴权密钥为空".to_string()));
        }

        Ok(Self { auth_type, key })
    }

    /// 生成带鉴权的下载 URL
    ///
    /// `base` 是 CDN 域名（可带协议、可带末尾斜杠），`object_key` 是对象路径（不带前导斜杠）。
    /// `content_disposition` 会作为查询参数带上，由 CDN 透传给源站（OSS 据此设置响应头）。
    pub fn sign_download_url(
        &self,
        base: &str,
        object_key: &str,
        content_disposition: Option<&str>,
        now: DateTime<Utc>,
    ) -> String {
        let base = base.trim_end_matches('/');
        let uri = format!("/{}", object_key.trim_start_matches('/'));
        let extra = query_suffix(content_disposition);

        match self.auth_type {
            CdnAuthType::A => {
                let timestamp = now.timestamp().to_string();
                let rand = random_token();
                let md5 = md5_hex(&self.payload_with_rand(&uri, &timestamp, &rand));
                format!("{base}{uri}?auth_key={timestamp}-{rand}-0-{md5}{extra}")
            },
            CdnAuthType::B => {
                let timestamp = (now + Duration::hours(CHINA_OFFSET_HOURS))
                    .format("%Y%m%d%H%M")
                    .to_string();
                let md5 = md5_hex(&self.payload_with_timestamp_first(&uri, &timestamp));
                format!("{base}/{timestamp}/{md5}{uri}{extra}")
            },
            CdnAuthType::C => {
                let timestamp = format!("{:X}", now.timestamp());
                let md5 = md5_hex(&self.payload_with_uri(&uri, &timestamp));
                format!("{base}/{md5}/{timestamp}{uri}{extra}")
            },
            CdnAuthType::F => {
                let timestamp = now.timestamp().to_string();
                let md5 = md5_hex(&self.payload_with_uri(&uri, &timestamp));
                format!("{base}{uri}?sign={md5}&time={timestamp}{extra}")
            },
        }
    }

    /// 方式 A 参与 MD5 的字符串：`URI-timestamp-rand-uid-PrivateKey`
    ///
    /// uid 文档说明「暂未使用，设置成 0 即可」，所以固定 0。
    fn payload_with_rand(&self, uri: &str, timestamp: &str, rand: &str) -> String {
        format!("{uri}-{timestamp}-{rand}-0-{}", self.key)
    }

    /// 方式 B 参与 MD5 的字符串：`PrivateKey+timestamp+Path`
    fn payload_with_timestamp_first(&self, uri: &str, timestamp: &str) -> String {
        format!("{}{}{}", self.key, timestamp, uri)
    }

    /// 方式 C/F 参与 MD5 的字符串：`PrivateKey+URI+timestamp`
    fn payload_with_uri(&self, uri: &str, timestamp: &str) -> String {
        format!("{}{}{}", self.key, uri, timestamp)
    }
}

/// 方式 A 的 rand：只要不含中划线即可，这里用 32 位十六进制（形如去掉了中划线的 UUID）
fn random_token() -> String {
    format!("{:032x}", Ulid::new().0)
}

/// 追加给源站的查询参数（鉴权参数之外的部分 CDN 会原样转发）
fn query_suffix(content_disposition: Option<&str>) -> String {
    match content_disposition {
        Some(value) => format!("&response-content-disposition={}", percent_encode(value)),
        None => String::new(),
    }
}

/// 按 RFC 3986 做最小百分号编码（只保留 unreserved 字符）
fn percent_encode(value: &str) -> String {
    const UNRESERVED: &[u8] = b"-_.~";

    let mut out = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || UNRESERVED.contains(byte) {
            out.push(*byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }

    out
}

/// 32 位小写十六进制 MD5
fn md5_hex(input: &str) -> String {
    let digest = Md5::digest(input.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 文档示例用的密钥
    const DOC_KEY: &str = "aliyuncdnexp1234";

    fn auth(auth_type: &str) -> CdnAuth {
        CdnAuth::new(auth_type, DOC_KEY.to_string()).expect("示例配置应当合法")
    }

    /// 1444435200 = 2015-10-10 08:00:00 UTC+8（阿里云方式 A 示例的时间）
    fn doc_time() -> DateTime<Utc> {
        DateTime::from_timestamp(1444435200, 0).expect("示例时间戳应当合法")
    }

    #[test]
    fn type_a_payload_matches_official_example() {
        let payload = auth("a").payload_with_rand("/video/standard/test.mp4", "1444435200", "0");

        assert_eq!(
            payload,
            "/video/standard/test.mp4-1444435200-0-0-aliyuncdnexp1234"
        );
        assert_eq!(
            md5_hex(&payload),
            "23bf85053008f5c0e791667a313e28ce",
            "方式 A 的 md5 应与文档示例一致"
        );
    }

    #[test]
    fn type_b_payload_matches_official_example() {
        // 方式 B 的时间戳在路径前面：PrivateKey+timestamp+Path
        let payload = auth("b").payload_with_timestamp_first(
            "/4/44/44c0909bcfc20a01afaf256ca99a8b8b.mp3",
            "201508150800",
        );

        assert_eq!(
            payload,
            "aliyuncdnexp1234201508150800/4/44/44c0909bcfc20a01afaf256ca99a8b8b.mp3"
        );
        assert_eq!(md5_hex(&payload), "9044548ef1527deadafa49a890a377f0");
    }

    #[test]
    fn type_c_and_f_payload_match_official_example() {
        // 方式 C 与 F 的待哈希串相同：PrivateKey+URI+timestamp（十六进制时间戳）
        for auth_type in ["c", "f"] {
            let payload = auth(auth_type).payload_with_uri("/test.flv", "55CE8100");

            assert_eq!(payload, "aliyuncdnexp1234/test.flv55CE8100");
            assert_eq!(md5_hex(&payload), "a37fa50a5fb8f71214b1e7c95ec7a1bd");
        }
    }

    #[test]
    fn type_a_url_is_self_consistent() {
        let url = auth("a").sign_download_url(
            "https://resource.example.com/",
            "tmp/uploads/abc",
            None,
            doc_time(),
        );

        let auth_key = url.split("auth_key=").nth(1).expect("URL 应带 auth_key");
        let parts: Vec<&str> = auth_key.split('-').collect();
        assert_eq!(
            parts.len(),
            4,
            "auth_key 应为 timestamp-rand-uid-md5: {url}"
        );
        assert_eq!(parts[0], "1444435200");
        assert_eq!(parts[1].len(), 32, "rand 应为 32 位十六进制: {url}");
        assert_eq!(parts[2], "0");
        assert_eq!(
            parts[3],
            md5_hex(&auth("a").payload_with_rand("/tmp/uploads/abc", parts[0], parts[1])),
            "URL 里的 md5 应能按文档公式复算出来"
        );
    }

    #[test]
    fn type_b_url_uses_china_time_and_path_segments() {
        let url = auth("b").sign_download_url(
            "https://resource.example.com",
            "/tmp/uploads/abc",
            None,
            doc_time(),
        );

        // 1444435200 是 UTC 的 2015-10-10 00:00，换成 UTC+8 的 YYYYMMDDHHMM 是 201510100800
        assert!(
            url.starts_with("https://resource.example.com/201510100800/"),
            "URL: {url}"
        );

        let mut segments = url
            .trim_start_matches("https://resource.example.com/201510100800/")
            .splitn(2, '/');
        let md5 = segments.next().expect("URL 应带 md5hash");
        assert_eq!(
            md5,
            md5_hex(&auth("b").payload_with_timestamp_first("/tmp/uploads/abc", "201510100800"))
        );
        assert_eq!(segments.next(), Some("tmp/uploads/abc"), "URL: {url}");
    }

    #[test]
    fn type_c_url_puts_hash_before_uppercase_hex_timestamp() {
        let url = auth("c").sign_download_url(
            "https://resource.example.com",
            "tmp/uploads/abc",
            None,
            doc_time(),
        );

        // 1444435200 = 0x56185500，方式 C 是「md5/十六进制时间戳/路径」
        assert!(
            url.starts_with("https://resource.example.com/"),
            "URL: {url}"
        );
        assert!(
            url.ends_with(&format!(
                "/{}/56185500/tmp/uploads/abc",
                md5_hex(&auth("c").payload_with_uri("/tmp/uploads/abc", "56185500"))
            )),
            "URL: {url}"
        );
    }

    #[test]
    fn type_f_url_keeps_query_and_encodes_disposition() {
        let url = auth("f").sign_download_url(
            "https://resource.example.com",
            "tmp/uploads/abc",
            Some("attachment; filename=\"report.txt\""),
            doc_time(),
        );

        assert!(url.contains("?sign="), "URL: {url}");
        assert!(url.contains("&time=1444435200"), "URL: {url}");
        assert!(
            url.ends_with(
                "&response-content-disposition=attachment%3B%20filename%3D%22report.txt%22"
            ),
            "URL: {url}"
        );
    }

    #[test]
    fn rejects_invalid_auth_type_and_empty_key() {
        assert!(CdnAuth::new("z", "key".to_string()).is_err());
        assert!(CdnAuth::new("a", "  ".to_string()).is_err());
        assert!(
            CdnAuth::new(" A ", "key".to_string()).is_ok(),
            "类型大小写与空格应被容忍"
        );
    }

    #[test]
    fn percent_encode_keeps_unreserved_only() {
        assert_eq!(percent_encode("aZ0-_.~"), "aZ0-_.~");
        assert_eq!(
            percent_encode("attachment; filename=\"x y.txt\""),
            "attachment%3B%20filename%3D%22x%20y.txt%22"
        );
    }
}
