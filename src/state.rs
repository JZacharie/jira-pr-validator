use crate::adapters::outbound::{
    fs_reports::FsDailyReportRepository, moshi::MoshiHttpClient,
};
use crate::application::ports::{
    AmarakiPort, DailyReportRepository, GitHubPort, MoshiPort,
};
use crate::clients::amaraki::AmarakiClient;
use crate::clients::github::GitHubClient;
use crate::config::Config;
use crate::domain::issue::IssueSummary;
use crate::domain::pr::PullRequestSummary;
use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub http: Client,
    pub github: Arc<dyn GitHubPort>,
    pub amaraki: Arc<dyn AmarakiPort>,
    pub moshi: Arc<dyn MoshiPort>,
    pub reports_repo: Arc<dyn DailyReportRepository>,
    pub pr_cache: EphemeralCache<(u64, Vec<PullRequestSummary>)>,
    pub issue_cache: EphemeralCache<(u64, Vec<IssueSummary>)>,
    pub pipelines_cache: EphemeralCache<Value>,
    pub quota_cache: EphemeralCache<Value>,
}

impl AppState {
    pub fn new(config: Config) -> Result<Self, reqwest::Error> {
        let http = Client::builder()
            .timeout(config.http_timeout)
            .pool_idle_timeout(Duration::from_secs(60))
            .pool_max_idle_per_host(8)
            .build()?;

        let github: Arc<dyn GitHubPort> = Arc::new(GitHubClient::new(
            http.clone(),
            config.github_api_base.clone(),
            config.github_owner.clone(),
        ));
        let amaraki: Arc<dyn AmarakiPort> = Arc::new(AmarakiClient::new(
            http.clone(),
            config.amaraki_url.clone(),
            config.amaraki_api_key.clone(),
            config.amaraki_auth_user.clone(),
            config.amaraki_auth_password.clone(),
        ));
        let moshi: Arc<dyn MoshiPort> = Arc::new(MoshiHttpClient::new(
            http.clone(),
            config.moshi_url.clone(),
            config.amaraki_api_key.clone(),
        ));
        let reports_repo: Arc<dyn DailyReportRepository> =
            Arc::new(FsDailyReportRepository::new(&config.data_dir));
        let ttl = config.cache_ttl;

        Ok(Self {
            config: Arc::new(config),
            http,
            github,
            amaraki,
            moshi,
            reports_repo,
            pr_cache: EphemeralCache::new(ttl),
            issue_cache: EphemeralCache::new(ttl),
            pipelines_cache: EphemeralCache::new(ttl),
            quota_cache: EphemeralCache::new(Duration::from_secs(30)),
        })
    }

    pub fn resolve_token<'a>(&'a self, header_token: Option<&'a str>) -> Option<&'a str> {
        header_token
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(self.config.github_token.as_deref())
    }
}

/// Process-local ephemeral read-through cache (12-Factor #6 compliant: purely acceleration,
/// never authoritative state, safe across horizontal replicas).
#[derive(Clone)]
pub struct EphemeralCache<T: Clone> {
    ttl: Duration,
    inner: Arc<RwLock<HashMap<String, (Instant, T)>>>,
}

impl<T: Clone> EphemeralCache<T> {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            inner: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn get(&self, key: &str) -> Option<T> {
        if self.ttl.is_zero() {
            return None;
        }
        let guard = self.inner.read().await;
        guard.get(key).and_then(|(inserted, val)| {
            if inserted.elapsed() < self.ttl {
                Some(val.clone())
            } else {
                None
            }
        })
    }

    pub async fn insert(&self, key: String, value: T) {
        if self.ttl.is_zero() {
            return;
        }
        let mut guard = self.inner.write().await;
        if guard.len() > 64 {
            guard.retain(|_, (ts, _)| ts.elapsed() < self.ttl);
        }
        guard.insert(key, (Instant::now(), value));
    }

    pub async fn invalidate_all(&self) {
        if self.ttl.is_zero() {
            return;
        }
        let mut guard = self.inner.write().await;
        guard.clear();
    }
}
