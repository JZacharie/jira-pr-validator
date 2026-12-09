pub mod ports;

use crate::domain::issue::IssueSummary;
use serde_json::Value;

/// Enrich running Amaraki jobs with cached issue metadata when available.
pub fn enrich_running_jobs(data: &mut Value, issues: &[IssueSummary]) {
    let Some(jobs) = data.get_mut("jobs").and_then(Value::as_array_mut) else {
        return;
    };
    for job in jobs.iter_mut() {
        let repo = job
            .pointer("/issue/repo")
            .and_then(Value::as_str)
            .or_else(|| job.get("repo").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        let issue_num = job
            .pointer("/issue/number")
            .and_then(Value::as_u64)
            .or_else(|| job.get("issue_number").and_then(Value::as_u64));
        if let Some(num) = issue_num
            && let Some(issue) = issues.iter().find(|it| {
                it.number == num
                    && (repo.is_empty()
                        || it.repo.eq_ignore_ascii_case(&repo)
                        || it.name_with_owner.eq_ignore_ascii_case(&repo))
            })
        {
            if let Some(issue_obj) = job.get_mut("issue").and_then(Value::as_object_mut) {
                let missing_title = issue_obj
                    .get("title")
                    .map(|v| v.is_null() || v.as_str() == Some(""))
                    .unwrap_or(true);
                if missing_title {
                    issue_obj.insert("title".to_string(), Value::String(issue.title.clone()));
                }
                let missing_url = issue_obj
                    .get("url")
                    .map(|v| v.is_null() || v.as_str() == Some(""))
                    .unwrap_or(true);
                if missing_url {
                    issue_obj.insert("url".to_string(), Value::String(issue.url.clone()));
                }
            }
            if let Some(obj) = job.as_object_mut() {
                obj.entry("issue_title")
                    .or_insert_with(|| Value::String(issue.title.clone()));
                obj.entry("issue_url")
                    .or_insert_with(|| Value::String(issue.url.clone()));
            }
        }
    }
}
