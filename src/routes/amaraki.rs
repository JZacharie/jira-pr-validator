use crate::domain::amaraki::{AmarakiTriggerPayload, FeatureRequest};
use crate::error::AppError;
use crate::state::AppState;
use axum::{Json, extract::State};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, Default)]
pub struct RepoActionRequest {
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub branch: String,
}

#[derive(Deserialize, Default)]
pub struct PromoteRequest {
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub source_env: String,
    #[serde(default)]
    pub target_env: String,
}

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

pub async fn trigger_report(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let result = state
        .amaraki
        .trigger(AmarakiTriggerPayload {
            agent: "agent-daily-digest".to_string(),
            instruction: "Génère le rapport de suivi journalier (daily digest) pour l'écosystème JZacharie (commits, PRs, issues) en français et en anglais, archive-le dans wiki/reports/daily/YYYY-MM-DD.md, publie-le sur Slack #ai et pousse le JSON structuré vers http://jira-pr-validator.jira-pr-validator.svc.cluster.local/api/reports/daily (POST avec Authorization: Bearer $AMARAKI_API_KEY).".to_string(),
            context: json!({
                "source": "jira-pr-validator",
                "action": "daily_report",
            }),
        })
        .await?;

    Ok(Json(result))
}

pub async fn trigger_news_replan(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let result = state
        .amaraki
        .trigger(AmarakiTriggerPayload {
            agent: "agent-product-owner".to_string(),
            instruction: "Exécute une veille / lecture des dernières news techniques, alertes sécurité/CVE, incidents OpenObserve et retours Slack, puis replanifie les issues GitHub de JZacharie : ajuste les priorités (priority/P0..P3), crée de nouvelles issues si nécessaire et mets à jour la balise <!-- AMARAKI_PLAN: ... -->.".to_string(),
            context: json!({
                "source": "jira-pr-validator",
                "action": "news_replan",
            }),
        })
        .await?;

    state.issue_cache.invalidate_all().await;
    Ok(Json(result))
}

pub async fn trigger_validate_tests(
    State(state): State<AppState>,
    body: Option<Json<RepoActionRequest>>,
) -> Result<Json<Value>, AppError> {
    let req = body.map(|b| b.0).unwrap_or_default();
    let repo = req.repo.trim();
    let branch = if req.branch.trim().is_empty() {
        "dev"
    } else {
        req.branch.trim()
    };
    let scope = if repo.is_empty() {
        "tous les dépôts actifs Section 9 (Kusanagi, Amaraki, Pylos, Mnemosyne, Moshi, jira-pr-validator)".to_string()
    } else {
        format!("le dépôt JZacharie/{repo} (branche {branch})")
    };

    let result = state
        .amaraki
        .trigger(AmarakiTriggerPayload {
            agent: "agent-issue-delivery".to_string(),
            instruction: format!(
                "Valide la suite de tests complète (tests unitaires, intégration, linters et workflows CI GitHub Actions) sur {scope}. Vérifie qu'aucune régression n'est présente, publie le statut de validation QA sur l'issue/PR associée et notifie Slack #ai."
            ),
            context: json!({
                "source": "jira-pr-validator",
                "action": "validate_tests",
                "repo": if repo.is_empty() { Value::Null } else { Value::String(repo.to_string()) },
                "branch": branch,
            }),
        })
        .await?;

    Ok(Json(result))
}

pub async fn trigger_promote(
    State(state): State<AppState>,
    body: Option<Json<PromoteRequest>>,
) -> Result<Json<Value>, AppError> {
    let req = body.map(|b| b.0).unwrap_or_default();
    let repo = req.repo.trim();
    if repo.is_empty() {
        return Err(AppError::BadRequest(
            "Le dépôt / service à basculer en prod est obligatoire.".to_string(),
        ));
    }
    let source_env = if req.source_env.trim().is_empty() {
        "dev"
    } else {
        req.source_env.trim()
    };
    let target_env = if req.target_env.trim().is_empty() {
        "prod"
    } else {
        req.target_env.trim()
    };

    let result = state
        .amaraki
        .trigger(AmarakiTriggerPayload {
            agent: "agent-issue-delivery".to_string(),
            instruction: format!(
                "Effectue la bascule {source_env} -> {target_env} pour JZacharie/{repo} : 1) Vérifie que tous les tests et checks CI sont verts sur {source_env}, 2) Crée et valide la PR de promotion vers main/prod et mets à jour les manifests GitOps dans JZacharie/jo3 si applicable, 3) Vérifie le rollout ArgoCD et la santé des pods en {target_env}, 4) Notifie Slack #ai."
            ),
            context: json!({
                "source": "jira-pr-validator",
                "action": "promote_dev_to_prod",
                "repo": repo,
                "source_env": source_env,
                "target_env": target_env,
            }),
        })
        .await?;

    state.pr_cache.invalidate_all().await;
    Ok(Json(result))
}
