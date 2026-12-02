//! HTTP 请求构造与响应断言
//!
//! 响应统一是 `Res<T>`：`{ code, data?, msg, success }`。断言一律看**业务码** `code`，
//! 因为本项目业务错误以 HTTP 200 + 非 200 业务码返回。

use axum::body::Body;
use axum::http::{Request, Response, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::Value;

/// 读取响应体的上限，防止大响应把测试内存打爆
const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

/// 测试请求默认携带的 User-Agent
pub const USER_AGENT: &str = "rust-web-template-it/1.0";

pub fn get_req(path: &str, token: Option<&str>) -> Request<Body> {
    build("GET", path, token, None, Vec::new())
}

pub fn post_empty_req(path: &str, token: Option<&str>) -> Request<Body> {
    build("POST", path, token, None, Vec::new())
}

pub fn delete_req(path: &str, token: Option<&str>) -> Request<Body> {
    build("DELETE", path, token, None, Vec::new())
}

pub fn post_form_req(path: &str, token: Option<&str>, form: &[(&str, &str)]) -> Request<Body> {
    let body = form_urlencoded::Serializer::new(String::new())
        .extend_pairs(form)
        .finish();
    build(
        "POST",
        path,
        token,
        Some("application/x-www-form-urlencoded"),
        body.into_bytes(),
    )
}

pub fn post_multipart_req(
    path: &str,
    token: Option<&str>,
    boundary: &str,
    body: Vec<u8>,
) -> Request<Body> {
    let content_type = format!("multipart/form-data; boundary={boundary}");
    build("POST", path, token, Some(&content_type), body)
}

pub fn post_json_req(path: &str, token: Option<&str>, body: &Value) -> Request<Body> {
    json_req("POST", path, token, body)
}

pub fn put_json_req(path: &str, token: Option<&str>, body: &Value) -> Request<Body> {
    json_req("PUT", path, token, body)
}

fn json_req(method: &str, path: &str, token: Option<&str>, body: &Value) -> Request<Body> {
    build(
        method,
        path,
        token,
        Some("application/json"),
        serde_json::to_vec(body).expect("序列化请求体失败"),
    )
}

fn build(
    method: &str,
    path: &str,
    token: Option<&str>,
    content_type: Option<&str>,
    body: Vec<u8>,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header(header::ACCEPT, "application/json")
        // 部分 handler 用 TypedHeader 取 UserAgent，缺失会 400，这里给个默认值
        .header(header::USER_AGENT, USER_AGENT);

    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some(content_type) = content_type {
        builder = builder.header(header::CONTENT_TYPE, content_type);
    }

    builder
        .body(Body::from(body))
        .unwrap_or_else(|e| panic!("构造请求 {method} {path} 失败: {e}"))
}

/// 一次响应：保留原始状态码、文本与解析后的 JSON
pub struct Resp {
    status: StatusCode,
    text: String,
    json: Value,
}

impl Resp {
    pub async fn from_response(res: Response<Body>) -> Self {
        let status = res.status();
        let bytes = res
            .into_body()
            .collect()
            .await
            .map(|c| c.to_bytes())
            .unwrap_or_default();

        assert!(
            bytes.len() <= MAX_BODY_BYTES,
            "响应体超过 {MAX_BODY_BYTES} 字节，测试拒绝读取"
        );

        let text = String::from_utf8_lossy(&bytes).to_string();
        let json = serde_json::from_str(&text).unwrap_or(Value::Null);

        Self { status, text, json }
    }

    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// HTTP 状态码
    pub fn http_code(&self) -> u16 {
        self.status.as_u16()
    }

    /// 业务码：非 JSON 响应（如 `/health`）退化为 HTTP 状态码
    pub fn code(&self) -> i64 {
        self.json
            .get("code")
            .and_then(Value::as_i64)
            .unwrap_or(self.status.as_u16() as i64)
    }

    pub fn success(&self) -> bool {
        self.json
            .get("success")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn msg(&self) -> &str {
        self.json.get("msg").and_then(Value::as_str).unwrap_or("")
    }

    /// `data` 字段，缺省为 `Null`
    pub fn data(&self) -> &Value {
        self.json.get("data").unwrap_or(&Value::Null)
    }

    pub fn json(&self) -> &Value {
        &self.json
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    #[track_caller]
    pub fn assert_code(&self, expected: i64) -> &Self {
        assert_eq!(
            self.code(),
            expected,
            "期望业务码 {expected}，实际 {}｜{}",
            self.code(),
            self.brief()
        );
        self
    }

    #[track_caller]
    pub fn assert_http_code(&self, expected: u16) -> &Self {
        assert_eq!(
            self.status.as_u16(),
            expected,
            "期望 HTTP {expected}，实际 {}｜{}",
            self.status.as_u16(),
            self.brief()
        );
        self
    }

    /// 成功响应（业务码 200）
    #[track_caller]
    pub fn assert_ok(&self) -> &Self {
        self.assert_code(200)
    }

    /// 不是鉴权拒绝（既非 401 也非 403），用于验证「这条路由通到了业务逻辑」
    #[track_caller]
    pub fn assert_not_auth_rejected(&self) -> &Self {
        assert!(
            !matches!(self.status.as_u16(), 401 | 403) && !matches!(self.code(), 401 | 403),
            "请求被鉴权层拒绝｜{}",
            self.brief()
        );
        self
    }

    /// 失败时的可读摘要：状态码 + msg + 截断后的响应体
    pub fn brief(&self) -> String {
        let text = if self.text.chars().count() > 500 {
            let head: String = self.text.chars().take(500).collect();
            format!("{head}…（已截断）")
        } else {
            self.text.clone()
        };
        format!(
            "status={} msg={:?} body={}",
            self.status.as_u16(),
            self.msg(),
            text
        )
    }
}
