use crate::error::AppError;
use crate::state::AppState;
use axum::{
    Json,
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
};
use serde::Deserialize;
use serde_json::{Value, json};
use urlencoding::encode;

const MAX_STT_AUDIO_BYTES: usize = 15 * 1024 * 1024;

#[derive(Deserialize)]
pub struct SttQuery {
    pub language: Option<String>,
}

pub async fn stt(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SttQuery>,
    body: Bytes,
) -> Result<Json<Value>, AppError> {
    if body.is_empty() {
        return Err(AppError::BadRequest("Audio vide ou manquant.".to_string()));
    }
    if body.len() > MAX_STT_AUDIO_BYTES {
        return Err(AppError::BadRequest(
            "Fichier audio trop volumineux (max 15 Mo).".to_string(),
        ));
    }

    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("audio/webm");

    let language = query
        .language
        .as_deref()
        .or_else(|| {
            headers
                .get("x-audio-language")
                .and_then(|v| v.to_str().ok())
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("fr");

    let url = format!(
        "{}/api/stt?language={}",
        state.config.moshi_url,
        encode(language)
    );
    let mut req = state
        .http
        .post(&url)
        .header(header::CONTENT_TYPE, content_type)
        .body(body);
    if let Some(ref key) = state.config.amaraki_api_key {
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

    Ok(Json(json!({
        "ok": true,
        "text": text,
        "language": out_lang,
        "duration_ms": payload.get("duration_ms").cloned().unwrap_or(Value::Null),
    })))
}
