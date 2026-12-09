use crate::error::AppError;
use crate::state::AppState;
use axum::{
    Json,
    extract::{Query, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
pub struct PipelinesQuery {
    pub owner: Option<String>,
    pub refresh: Option<String>,
}

pub async fn list_pipelines(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PipelinesQuery>,
) -> Result<Json<Value>, AppError> {
    let owner = query
        .owner
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&state.config.github_owner)
        .to_string();
    let force_refresh = query.refresh.as_deref() == Some("1");
    let header_token = headers
        .get("x-github-token")
        .and_then(|v| v.to_str().ok());
    let token = state.resolve_token(header_token);

    if !force_refresh
        && header_token.is_none()
        && let Some(cached) = state.pipelines_cache.get(&owner).await
    {
        return Ok(Json(cached));
    }

    let result = state.github.list_pipelines(token, &owner).await?;
    if header_token.is_none() {
        state.pipelines_cache.insert(owner, result.clone()).await;
    }

    Ok(Json(result))
}
