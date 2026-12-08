use crate::state::AppState;
use axum::{Json, extract::State};
use serde_json::{Value, json};

pub async fn descriptor(State(state): State<AppState>) -> Json<Value> {
    let base_url = &state.config.base_url;
    Json(json!({
        "key": "org.zacharie.jira.pr-validator",
        "name": "JZacharie PR Validator",
        "description": "Liste, inspecte et valide rapidement les Pull Requests en cours sur JZacharie depuis Jira.",
        "vendor": {
            "name": "JZacharie (jo3)",
            "url": base_url,
        },
        "baseUrl": base_url,
        "authentication": { "type": "none" },
        "lifecycle": {
            "installed": "/healthz",
        },
        "scopes": ["READ"],
        "modules": {
            "generalPages": [
                {
                    "key": "jzacharie-pr-validator-page",
                    "location": "system.top.navigation.bar",
                    "name": { "value": "PRs JZacharie" },
                    "url": "/?jira=1",
                }
            ]
        }
    }))
}
