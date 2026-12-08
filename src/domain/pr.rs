use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Label {
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestSummary {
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestListResponse {
    pub total_count: u64,
    pub prs: Vec<PullRequestSummary>,
    pub owner: String,
    pub has_server_token: bool,
    pub cached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrFile {
    pub filename: String,
    pub status: String,
    pub additions: u64,
    pub deletions: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrReview {
    pub user: String,
    pub state: String,
    pub submitted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrCheck {
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestDetails {
    pub number: u64,
    pub title: String,
    pub body: String,
    pub url: String,
    pub state: String,
    pub draft: bool,
    pub mergeable: Option<bool>,
    pub mergeable_state: Option<String>,
    pub head_ref: Option<String>,
    pub base_ref: Option<String>,
    pub additions: u64,
    pub deletions: u64,
    pub changed_files: u64,
    pub commits: u64,
    pub author: String,
    pub files: Vec<PrFile>,
    pub reviews: Vec<PrReview>,
    pub checks: Vec<PrCheck>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ApproveRequest {
    pub comment: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct MergeRequest {
    pub merge_method: Option<String>,
}

impl MergeRequest {
    pub fn normalized_method(&self) -> &'static str {
        match self.merge_method.as_deref() {
            Some("merge") => "merge",
            Some("rebase") => "rebase",
            _ => "squash",
        }
    }
}

pub fn is_bot_login(login: &str, user_type: Option<&str>) -> bool {
    user_type == Some("Bot")
        || login.ends_with("[bot]")
        || login.eq_ignore_ascii_case("renovate")
        || login.eq_ignore_ascii_case("dependabot")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_bots() {
        assert!(is_bot_login("renovate[bot]", Some("Bot")));
        assert!(is_bot_login("dependabot", Some("User")));
        assert!(!is_bot_login("JZacharie", Some("User")));
    }

    #[test]
    fn normalizes_merge_method() {
        assert_eq!(MergeRequest { merge_method: None }.normalized_method(), "squash");
        assert_eq!(
            MergeRequest {
                merge_method: Some("rebase".into())
            }
            .normalized_method(),
            "rebase"
        );
        assert_eq!(
            MergeRequest {
                merge_method: Some("invalid".into())
            }
            .normalized_method(),
            "squash"
        );
    }
}
