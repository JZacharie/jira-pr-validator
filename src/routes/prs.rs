use crate::domain::pr::{ApproveRequest, MergeRequest, PullRequestDetails, PullRequestListResponse};
use crate::error::AppError;
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize, Default)]
pub struct ListQuery {
    pub owner: Option<String>,
    pub refresh: Option<u8>,
}

fn header_token(headers: &HeaderMap) -> Option<&str> {
    headers.get("x-github-token").and_then(|v| v.to_str().ok())
}

pub async fn list_prs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<PullRequestListResponse>, AppError> {
    let owner = query
        .owner
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&state.config.github_owner)
        .to_string();

    let custom_token = header_token(&headers).map(str::trim).filter(|s| !s.is_empty());
    let bypass_cache = query.refresh.unwrap_or(0) > 0 || custom_token.is_some();

    if !bypass_cache {
        if let Some((total_count, prs)) = state.pr_cache.get(&owner).await {
            return Ok(Json(PullRequestListResponse {
                total_count,
                prs,
                owner,
                has_server_token: state.config.has_server_token(),
                cached: true,
            }));
        }
    }

    let token = state.resolve_token(custom_token);
    let (total_count, prs) = state.github.list_open_prs(token, &owner).await?;

    if custom_token.is_none() {
        state
            .pr_cache
            .insert(owner.clone(), (total_count, prs.clone()))
            .await;
    }

    Ok(Json(PullRequestListResponse {
        total_count,
        prs,
        owner,
        has_server_token: state.config.has_server_token(),
        cached: false,
    }))
}

pub async fn get_pr(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((owner, repo, number)): Path<(String, String, u64)>,
) -> Result<Json<PullRequestDetails>, AppError> {
    let token = state.resolve_token(header_token(&headers));
    let details = state
        .github
        .get_pr_details(token, &owner, &repo, number)
        .await?;
    Ok(Json(details))
}

fn require_token<'a>(state: &'a AppState, headers: &'a HeaderMap) -> Result<&'a str, AppError> {
    state.resolve_token(header_token(headers)).ok_or_else(|| {
        AppError::Unauthorized(
            "Aucun token GitHub configuré (ni GITHUB_TOKEN sur jo3, ni token personnel dans Réglages)."
                .to_string(),
        )
    })
}

pub async fn approve_pr(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((owner, repo, number)): Path<(String, String, u64)>,
    body: Option<Json<ApproveRequest>>,
) -> Result<Json<Value>, AppError> {
    let token = require_token(&state, &headers)?;
    let comment = body.and_then(|Json(b)| b.comment);
    let result = state
        .github
        .approve_pr(token, &owner, &repo, number, comment.as_deref())
        .await?;
    Ok(Json(result))
}

pub async fn merge_pr(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((owner, repo, number)): Path<(String, String, u64)>,
    body: Option<Json<MergeRequest>>,
) -> Result<Json<Value>, AppError> {
    let token = require_token(&state, &headers)?;
    let req = body.map(|Json(b)| b).unwrap_or_default();
    let result = state
        .github
        .merge_pr(token, &owner, &repo, number, req.normalized_method())
        .await?;
    state.pr_cache.invalidate_all().await;
    Ok(Json(result))
}

pub async fn close_pr(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((owner, repo, number)): Path<(String, String, u64)>,
) -> Result<Json<Value>, AppError> {
    let token = require_token(&state, &headers)?;
    let result = state.github.close_pr(token, &owner, &repo, number).await?;
    state.pr_cache.invalidate_all().await;
    Ok(Json(result))
}
