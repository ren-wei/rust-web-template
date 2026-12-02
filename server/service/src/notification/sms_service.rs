use chrono::Utc;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;

use server_config::model::AliyunSmsConfig;
use server_global::{project_error, project_warn};
use tracing::instrument;

use super::{NotificationError, SendResult};

/// 阿里云短信服务
#[derive(Clone)]
pub struct SmsService {
    config: AliyunSmsConfig,
    client: Client,
}

impl SmsService {
    /// 创建短信服务实例
    #[instrument(skip_all)]
    pub fn new(config: AliyunSmsConfig) -> Self {
        Self {
            config,
            client: Client::new(),
        }
    }

    /// 发送验证码短信
    #[instrument(skip(self, code), fields(phone_number = %phone_number))]
    pub async fn send_verification_code(
        &self,
        phone_number: &str,
        code: &str,
    ) -> Result<SendResult, NotificationError> {
        // 验证手机号格式（简单验证）
        if !self.is_valid_phone(phone_number) {
            project_warn!(
                "SMS verification code rejected: invalid phone format, phone={}",
                phone_number
            );
            return Err(NotificationError::InvalidRecipient(
                phone_number.to_string(),
            ));
        }

        // 构建请求参数
        let params = self.build_sms_params(phone_number, code);

        // 发送请求
        self.send_sms_request(params).await
    }

    /// 验证手机号格式
    fn is_valid_phone(&self, phone: &str) -> bool {
        // 简单验证：中国大陆手机号 11位，以1开头
        if phone.len() != 11 {
            return false;
        }
        phone.starts_with('1') && phone.chars().all(|c| c.is_ascii_digit())
    }

    /// 构建短信请求参数
    fn build_sms_params(&self, phone_number: &str, code: &str) -> HashMap<String, String> {
        let mut params = HashMap::new();

        // 阿里云短信API参数
        params.insert("PhoneNumbers".to_string(), phone_number.to_string());
        params.insert("SignName".to_string(), self.config.sign_name.clone());
        params.insert(
            "TemplateCode".to_string(),
            self.config.template_code.clone(),
        );

        // 模板参数
        let template_param = serde_json::json!({
            "code": code
        });
        params.insert("TemplateParam".to_string(), template_param.to_string());

        // 公共参数
        params.insert("Action".to_string(), "SendSms".to_string());
        params.insert("Version".to_string(), "2017-05-25".to_string());
        params.insert("RegionId".to_string(), "cn-hangzhou".to_string());
        params.insert("Format".to_string(), "JSON".to_string());
        params.insert(
            "Timestamp".to_string(),
            Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        );
        params.insert("SignatureNonce".to_string(), ulid::Ulid::new().to_string());
        params.insert("AccessKeyId".to_string(), self.config.access_key_id.clone());
        params.insert("SignatureMethod".to_string(), "HMAC-SHA1".to_string());
        params.insert("SignatureVersion".to_string(), "1.0".to_string());

        params
    }

    /// 发送短信请求
    #[instrument(skip(self, params), fields(phone = tracing::field::Empty))]
    async fn send_sms_request(
        &self,
        params: HashMap<String, String>,
    ) -> Result<SendResult, NotificationError> {
        let phone = params.get("PhoneNumbers").map(String::as_str).unwrap_or("");
        tracing::Span::current().record("phone", tracing::field::display(phone));
        // 计算签名
        let signature = self.calculate_signature(&params);

        // 构建完整URL
        let url = format!(
            "{}?Signature={}&{}",
            self.config.endpoint,
            urlencoding::encode(&signature),
            self.build_query_string(&params)
        );

        // 发送请求
        let response = self.client.get(&url).send().await.map_err(|e| {
            project_error!("Failed to send SMS request: phone={phone}, err={e}");
            NotificationError::SmsError(format!("请求发送失败: {e}"))
        })?;

        let status = response.status();
        let body = response.text().await.map_err(|e| {
            project_error!("Failed to read SMS response: phone={phone}, err={e}");
            NotificationError::SmsError(format!("读取响应失败: {e}"))
        })?;

        if !status.is_success() {
            project_error!(
                "Failed to send SMS: gateway returned non-success status, phone={}, status={}, body={}",
                phone,
                status,
                body
            );
            return Err(NotificationError::SmsError(format!(
                "HTTP错误: {} - {}",
                status, body
            )));
        }

        // 解析响应
        let sms_response: AliyunSmsResponse = serde_json::from_str(&body).map_err(|e| {
            project_error!("Failed to parse SMS response: phone={phone}, body={body}, err={e}");
            NotificationError::SmsError(format!("解析响应失败: {e}"))
        })?;

        if sms_response.code == "OK" {
            Ok(SendResult {
                message: "短信发送成功".to_string(),
                message_id: sms_response.biz_id,
            })
        } else {
            project_error!(
                "Failed to send SMS: gateway returned error, phone={}, code={}, message={}",
                phone,
                sms_response.code,
                sms_response.message
            );
            Err(NotificationError::SmsError(format!(
                "阿里云返回错误: {} - {}",
                sms_response.code, sms_response.message
            )))
        }
    }

    /// 计算签名
    fn calculate_signature(&self, params: &HashMap<String, String>) -> String {
        use hmac::{Hmac, Mac};
        use sha1::Sha1;

        // 排序参数
        let sorted_params: Vec<_> = params.iter().collect::<Vec<_>>();
        let sorted_params = {
            let mut v = sorted_params;
            v.sort_by(|a, b| a.0.cmp(b.0));
            v
        };

        // 构建签名字符串
        let query_string = sorted_params
            .iter()
            .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&");

        let string_to_sign = format!("GET&%2F&{}", urlencoding::encode(&query_string));

        // 计算HMAC-SHA1
        type HmacSha1 = Hmac<Sha1>;
        let mut mac =
            HmacSha1::new_from_slice(format!("{}&", self.config.access_key_secret).as_bytes())
                .expect("HMAC can take key of any size");
        mac.update(string_to_sign.as_bytes());
        let result = mac.finalize();
        let signature_bytes = result.into_bytes();

        base64::encode(&signature_bytes)
    }

    /// 构建查询字符串
    fn build_query_string(&self, params: &HashMap<String, String>) -> String {
        params
            .iter()
            .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
            .collect::<Vec<_>>()
            .join("&")
    }
}

/// 阿里云短信响应
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct AliyunSmsResponse {
    #[serde(rename = "Code")]
    code: String,
    #[serde(rename = "Message")]
    message: String,
    #[serde(rename = "BizId")]
    biz_id: Option<String>,
    #[serde(rename = "RequestId")]
    request_id: String,
}

/// Base64编码（简化实现）
mod base64 {
    pub fn encode(input: &[u8]) -> String {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD.encode(input)
    }
}
