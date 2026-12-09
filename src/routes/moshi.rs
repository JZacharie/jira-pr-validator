use crate::error::AppError;
use crate::state::AppState;
use axum::{
    Json,
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, header},
};
use serde::Deserialize;
use serde_json::Value;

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

    let result = state.moshi.transcribe(&body, content_type, language).await?;
    Ok(Json(result))
}
