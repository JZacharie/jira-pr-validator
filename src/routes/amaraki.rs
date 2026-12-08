use crate::domain::amaraki::{AmarakiTriggerPayload, FeatureRequest};
use crate::error::AppError;
use crate::state::AppState;
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub async fn trigger_plan(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let result = state
        .amaraki
        .trigger(AmarakiTriggerPayload {
            agent: "agent-product-owner".to_string(),
            instruction: "Exécute un cycle complet de triage et de planification cross-projets sur JZacharie : rafraîchis les statuts, estime le temps nécessaire et le nombre de tokens nécessaires pour chaque issue priorisée, vérifie les tokens/quota disponibles dans OpenObserve (antigravity_llm_usage / antigravity_events) pour le développement, et publie la balise <!-- AMARAKI_PLAN: time=... | tokens=... | available=... | capacity=... --> dans les commentaires des issues.".to_string(),
            context: json!({
                "source": "jira-pr-validator",
                "action": "plan",
            }),
        })
        .await?;

    state.issue_cache.invalidate_all().await;
    Ok(Json(result))
}

pub async fn create_feature(
    State(state): State<AppState>,
    Json(req): Json<FeatureRequest>,
) -> Result<Json<Value>, AppError> {
    if req.description.trim().is_empty() {
        return Err(AppError::BadRequest(
            "La description de la fonctionnalité est obligatoire.".to_string(),
        ));
    }

    let target_repo = req.target_repo.trim();
    let priority = req.normalized_priority().to_string();
    let instruction = req.build_instruction();

    let result = state
        .amaraki
        .trigger(AmarakiTriggerPayload {
            agent: "agent-product-owner".to_string(),
            instruction,
            context: json!({
                "source": "jira-pr-validator",
                "action": "create_feature_issues",
                "target_repo": if target_repo.is_empty() { Value::Null } else { Value::String(target_repo.to_string()) },
                "priority": priority,
                "auto_plan": req.auto_plan,
            }),
        })
        .await?;

    state.issue_cache.invalidate_all().await;
    Ok(Json(result))
}
