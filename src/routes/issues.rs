use crate::domain::amaraki::{AmarakiTriggerPayload, LaunchIssueRequest};
use crate::domain::issue::{IssueDetails, IssueListResponse};
use crate::error::AppError;
use crate::routes::prs::ListQuery;
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use serde_json::{Value, json};

fn header_token(headers: &HeaderMap) -> Option<&str> {
    headers.get("x-github-token").and_then(|v| v.to_str().ok())
}

pub async fn list_issues(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<IssueListResponse>, AppError> {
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
        if let Some((total_count, issues)) = state.issue_cache.get(&owner).await {
            return Ok(Json(IssueListResponse {
                total_count,
                issues,
                owner,
                has_amaraki_key: state.config.has_amaraki_key(),
                cached: true,
            }));
        }
    }

    let token = state.resolve_token(custom_token);
    let (total_count, issues) = state.github.list_open_issues(token, &owner).await?;

    if custom_token.is_none() {
        state
            .issue_cache
            .insert(owner.clone(), (total_count, issues.clone()))
            .await;
    }

    Ok(Json(IssueListResponse {
        total_count,
        issues,
        owner,
        has_amaraki_key: state.config.has_amaraki_key(),
        cached: false,
    }))
}

pub async fn get_issue(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((owner, repo, number)): Path<(String, String, u64)>,
) -> Result<Json<IssueDetails>, AppError> {
    let token = state.resolve_token(header_token(&headers));
    let details = state
        .github
        .get_issue_details(token, &owner, &repo, number)
        .await?;
    Ok(Json(details))
}

pub async fn launch_issue(
    State(state): State<AppState>,
    Path((owner, repo, number)): Path<(String, String, u64)>,
    body: Option<Json<LaunchIssueRequest>>,
) -> Result<Json<Value>, AppError> {
    let req = body.map(|Json(b)| b).unwrap_or_default();
    let agent = req.resolved_agent();
    let title = req
        .title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| format!("Issue #{number}"));

    let instruction = format!(
        "Traite exclusivement l'issue {owner}/{repo}#{number} (« {title} »). \
         Passe son label à status/in-progress, implémente la solution complète, exécute tous les tests locaux, \
         valide en QA (namespace amaraki-qa) si applicable puis nettoie QA, et ouvre une PR vers main avec \"Closes #{number}\". \
         Ne traite aucune autre issue dans ce run et ne merge pas la PR."
    );

    let result = state
        .amaraki
        .trigger(AmarakiTriggerPayload {
            agent: agent.to_string(),
            instruction,
            context: json!({
                "source": "jira-pr-validator",
                "repo": format!("{owner}/{repo}"),
                "issue_number": number,
                "issue_url": format!("https://github.com/{owner}/{repo}/issues/{number}"),
            }),
        })
        .await?;

    state.issue_cache.invalidate_all().await;
    Ok(Json(result))
}
