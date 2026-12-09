use crate::error::AppError;
use crate::state::AppState;
use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Deserialize)]
pub struct DailyReportQuery {
    pub date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DailyReportsStore {
    #[serde(default)]
    pub reports: BTreeMap<String, Value>,
}

fn store_path(state: &AppState) -> PathBuf {
    PathBuf::from(&state.config.data_dir).join("daily-reports.json")
}

fn is_valid_date(date: &str) -> bool {
    date.len() == 10 && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok()
}

fn read_store(path: &PathBuf) -> Result<DailyReportsStore, AppError> {
    match std::fs::read_to_string(path) {
        Ok(raw) => {
            let parsed: DailyReportsStore = serde_json::from_str(&raw).unwrap_or_default();
            Ok(parsed)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(DailyReportsStore::default()),
        Err(e) => Err(AppError::Internal(format!(
            "Impossible de lire {}: {e}",
            path.display()
        ))),
    }
}

fn write_store(path: &PathBuf, store: &DailyReportsStore) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            AppError::Internal(format!("Impossible de créer {}: {e}", parent.display()))
        })?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(store)
        .map_err(|e| AppError::Internal(format!("Sérialisation JSON impossible: {e}")))?;
    std::fs::write(&tmp, json).map_err(|e| {
        AppError::Internal(format!("Écriture impossible {}: {e}", tmp.display()))
    })?;
    std::fs::rename(&tmp, path).map_err(|e| {
        AppError::Internal(format!("Renommage impossible {}: {e}", path.display()))
    })?;
    Ok(())
}

fn verify_bearer(headers: &HeaderMap, expected: Option<&str>) -> bool {
    let Some(secret) = expected.map(str::trim).filter(|s| !s.is_empty()) else {
        return false;
    };
    let Some(auth) = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(token) = auth.strip_prefix("Bearer ").or_else(|| auth.strip_prefix("bearer ")) else {
        return false;
    };
    let provided = token.trim();
    if provided.len() != secret.len() {
        return false;
    }
    provided
        .bytes()
        .zip(secret.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

fn normalize_lang_block(val: Option<&Value>, lang: &str) -> Result<Value, AppError> {
    let obj = val
        .and_then(Value::as_object)
        .ok_or_else(|| AppError::BadRequest(format!("Le champ \"{lang}\" doit être un objet {{ features, modules, security }}.")))?;
    let mut out = Map::new();
    for key in ["features", "modules", "security"] {
        match obj.get(key) {
            None => {
                out.insert(key.to_string(), Value::Array(Vec::new()));
            }
            Some(Value::Array(arr)) => {
                out.insert(key.to_string(), Value::Array(arr.clone()));
            }
            Some(_) => {
                return Err(AppError::BadRequest(format!(
                    "Le champ \"{lang}.{key}\" doit être un tableau."
                )));
            }
        }
    }
    Ok(Value::Object(out))
}

pub async fn get_daily_report(
    State(state): State<AppState>,
    Query(query): Query<DailyReportQuery>,
) -> Result<Json<Value>, AppError> {
    let path = store_path(&state);
    let store = read_store(&path)?;
    let mut dates: Vec<String> = store.reports.keys().cloned().collect();
    dates.sort_by(|a, b| b.cmp(a));

    if let Some(date_param) = query.date.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        if !is_valid_date(date_param) {
            return Err(AppError::BadRequest(
                "Paramètre date invalide (format attendu : YYYY-MM-DD).".to_string(),
            ));
        }
        return match store.reports.get(date_param) {
            Some(report) => Ok(Json(json!({
                "date": date_param,
                "dates": dates,
                "report": report,
            }))),
            None => Err(AppError::Upstream {
                status: StatusCode::NOT_FOUND,
                message: "Rapport introuvable pour cette date.".to_string(),
                details: Some(json!({ "date": date_param, "dates": dates })),
            }),
        };
    }

    let latest_date = dates.first().cloned();
    let report = latest_date
        .as_ref()
        .and_then(|d| store.reports.get(d))
        .cloned();
    Ok(Json(json!({
        "date": latest_date,
        "dates": dates,
        "report": report,
    })))
}

pub async fn post_daily_report(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, AppError> {
    if !verify_bearer(&headers, state.config.amaraki_api_key.as_deref()) {
        return Err(AppError::Upstream {
            status: StatusCode::UNAUTHORIZED,
            message: "Unauthorized".to_string(),
            details: None,
        });
    }

    let obj = body
        .as_object()
        .ok_or_else(|| AppError::BadRequest("Corps JSON invalide.".to_string()))?;
    let date = obj
        .get("date")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| is_valid_date(s))
        .ok_or_else(|| {
            AppError::BadRequest("Le champ \"date\" est obligatoire au format YYYY-MM-DD.".to_string())
        })?
        .to_string();

    let fr = normalize_lang_block(obj.get("fr"), "fr")?;
    let en = normalize_lang_block(obj.get("en"), "en")?;
    let repos: Vec<Value> = obj
        .get("repos")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| Value::String(s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let stats = obj
        .get("stats")
        .filter(|v| v.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let generated_at = obj
        .get("generated_at")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| Utc::now().to_rfc3339());

    let report = json!({
        "date": date,
        "generated_at": generated_at,
        "repos": repos,
        "stats": stats,
        "fr": fr,
        "en": en,
    });

    let path = store_path(&state);
    let mut store = read_store(&path)?;
    store.reports.insert(date.clone(), report.clone());
    write_store(&path, &store)?;

    let mut dates: Vec<String> = store.reports.keys().cloned().collect();
    dates.sort_by(|a, b| b.cmp(a));

    Ok(Json(json!({
        "ok": true,
        "date": date,
        "dates": dates,
        "report": report,
    })))
}
