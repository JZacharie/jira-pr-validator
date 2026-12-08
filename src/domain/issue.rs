use crate::domain::pr::Label;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueSummary {
    pub id: u64,
    pub number: u64,
    pub title: String,
    pub url: String,
    pub owner: String,
    pub repo: String,
    pub name_with_owner: String,
    pub author: String,
    pub author_avatar: String,
    pub is_bot: bool,
    pub is_draft: bool,
    pub labels: Vec<Label>,
    pub created_at: String,
    pub updated_at: String,
    pub comments: u64,
    pub priority: String,
    pub status: String,
    pub issue_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueListResponse {
    pub total_count: u64,
    pub issues: Vec<IssueSummary>,
    pub owner: String,
    pub has_amaraki_key: bool,
    pub cached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueComment {
    pub user: String,
    pub body: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanEstimate {
    pub time: String,
    pub tokens: String,
    pub available: String,
    pub capacity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueDetails {
    pub number: u64,
    pub title: String,
    pub body: String,
    pub url: String,
    pub state: String,
    pub author: String,
    pub labels: Vec<Label>,
    pub plan_estimate: Option<PlanEstimate>,
    pub comments: Vec<IssueComment>,
}

pub fn extract_label_prefix(labels: &[Label], prefix: &str) -> String {
    labels
        .iter()
        .find_map(|l| l.name.strip_prefix(prefix).map(ToString::to_string))
        .unwrap_or_default()
}

pub fn priority_rank(priority: &str) -> u8 {
    match priority {
        "P0" => 0,
        "P1" => 1,
        "P2" => 2,
        "P3" => 3,
        _ => 9,
    }
}

pub fn status_rank(status: &str) -> u8 {
    match status {
        "ready" => 0,
        "in-progress" => 1,
        "needs-triage" => 2,
        "blocked" => 3,
        _ => 4,
    }
}

/// Parses the latest `<!-- AMARAKI_PLAN: time=... | tokens=... | available=... | capacity=... -->` marker.
pub fn parse_plan_estimate(comments: &[IssueComment]) -> Option<PlanEstimate> {
    for comment in comments.iter().rev() {
        if let Some(estimate) = parse_plan_from_text(&comment.body) {
            return Some(estimate);
        }
    }
    None
}

fn parse_plan_from_text(text: &str) -> Option<PlanEstimate> {
    let lower = text.to_ascii_lowercase();
    let start_idx = lower.find("<!--")?;
    let mut search_from = start_idx;

    while let Some(rel_open) = lower[search_from..].find("<!--") {
        let open = search_from + rel_open;
        let after_open = open + 4;
        let Some(rel_close) = lower[after_open..].find("-->") else {
            break;
        };
        let close = after_open + rel_close;
        let inner = text[after_open..close].trim();
        let inner_lower = inner.to_ascii_lowercase();

        if inner_lower.starts_with("amaraki_plan:") {
            let payload = inner["amaraki_plan:".len()..].trim();
            let mut estimate = PlanEstimate {
                time: String::new(),
                tokens: String::new(),
                available: String::new(),
                capacity: String::new(),
            };
            for part in payload.split('|') {
                if let Some((k, v)) = part.split_once('=') {
                    match k.trim().to_ascii_lowercase().as_str() {
                        "time" => estimate.time = v.trim().to_string(),
                        "tokens" => estimate.tokens = v.trim().to_string(),
                        "available" => estimate.available = v.trim().to_string(),
                        "capacity" => estimate.capacity = v.trim().to_string(),
                        _ => {}
                    }
                }
            }
            return Some(estimate);
        }
        search_from = close + 3;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_latest_amaraki_plan_marker() {
        let comments = vec![
            IssueComment {
                user: "bot".into(),
                body: "<!-- AMARAKI_PLAN: time=2h | tokens=50k | available=200k | capacity=high -->".into(),
                created_at: "2026-12-01T10:00:00Z".into(),
            },
            IssueComment {
                user: "bot".into(),
                body: "Updated:\n<!-- amaraki_plan: time=45m | tokens=18k | available=500k | capacity=OK -->".into(),
                created_at: "2026-12-02T10:00:00Z".into(),
            },
        ];

        let plan = parse_plan_estimate(&comments).expect("plan should parse");
        assert_eq!(plan.time, "45m");
        assert_eq!(plan.tokens, "18k");
        assert_eq!(plan.available, "500k");
        assert_eq!(plan.capacity, "OK");
    }
}
