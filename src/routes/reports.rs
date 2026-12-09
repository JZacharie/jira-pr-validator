use crate::domain::report::{is_valid_date, validate_daily_report_payload};
use crate::error::AppError;
use crate::state::AppState;
use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
pub struct DailyReportQuery {
    pub date: Option<String>,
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

pub async fn get_daily_report(
    State(state): State<AppState>,
    Query(query): Query<DailyReportQuery>,
) -> Result<Json<Value>, AppError> {
    let store = state.reports_repo.load_store()?;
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

    let (date, report) = validate_daily_report_payload(&body)?;
    let mut store = state.reports_repo.load_store()?;
    store.reports.insert(date.clone(), report.clone());
    state.reports_repo.save_store(&store)?;

    let mut dates: Vec<String> = store.reports.keys().cloned().collect();
    dates.sort_by(|a, b| b.cmp(a));

    Ok(Json(json!({
        "ok": true,
        "date": date,
        "dates": dates,
        "report": report,
    })))
}
