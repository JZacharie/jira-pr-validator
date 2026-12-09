use crate::application::ports::{BoxFuture, MoshiPort};
use crate::error::AppError;
use reqwest::{Client, StatusCode, header};
use serde_json::{Value, json};
use urlencoding::encode;

#[derive(Clone)]
pub struct MoshiHttpClient {
    http: Client,
    base_url: String,
    api_key: Option<String>,
}

impl MoshiHttpClient {
    pub fn new(http: Client, base_url: String, api_key: Option<String>) -> Self {
        Self {
            http,
            base_url,
            api_key,
        }
    }
}

impl MoshiPort for MoshiHttpClient {
    fn transcribe<'a>(
        &'a self,
        audio: &'a [u8],
        content_type: &'a str,
        language: &'a str,
    ) -> BoxFuture<'a, Result<Value, AppError>> {
        Box::pin(async move {
            let url = format!("{}/api/stt?language={}", self.base_url, encode(language));
            let mut req = self
                .http
                .post(&url)
                .header(header::CONTENT_TYPE, content_type)
                .body(audio.to_vec());
            if let Some(ref key) = self.api_key {
                req = req.bearer_auth(key);
            }

            let resp = req.send().await.map_err(|_| AppError::Upstream {
                status: StatusCode::SERVICE_UNAVAILABLE,
                message: "Service Moshi STT indisponible".to_string(),
                details: None,
            })?;

            let status = resp.status();
            let raw = resp.text().await.unwrap_or_default();
            let payload: Value =
                serde_json::from_str(&raw).unwrap_or_else(|_| json!({ "detail": raw }));

            if !status.is_success() {
                let msg = payload
                    .get("error")
                    .or_else(|| payload.get("detail"))
                    .or_else(|| payload.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or("Erreur Moshi STT");
                return Err(AppError::Upstream {
                    status: if status == StatusCode::BAD_REQUEST {
                        StatusCode::BAD_REQUEST
                    } else {
                        StatusCode::BAD_GATEWAY
                    },
                    message: format!("Erreur Moshi STT ({}): {msg}", status.as_u16()),
                    details: Some(payload),
                });
            }

            let text = payload
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let out_lang = payload
                .get("language")
                .and_then(Value::as_str)
                .unwrap_or(language);

            Ok(json!({
                "ok": true,
                "text": text,
                "language": out_lang,
                "duration_ms": payload.get("duration_ms").cloned().unwrap_or(Value::Null),
            }))
        })
    }
}
