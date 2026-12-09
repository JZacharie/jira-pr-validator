use crate::application::ports::DailyReportRepository;
use crate::domain::report::DailyReportsStore;
use crate::error::AppError;
use std::path::PathBuf;

#[derive(Clone)]
pub struct FsDailyReportRepository {
    path: PathBuf,
}

impl FsDailyReportRepository {
    pub fn new(data_dir: &str) -> Self {
        Self {
            path: PathBuf::from(data_dir).join("daily-reports.json"),
        }
    }
}

impl DailyReportRepository for FsDailyReportRepository {
    fn load_store(&self) -> Result<DailyReportsStore, AppError> {
        match std::fs::read_to_string(&self.path) {
            Ok(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(DailyReportsStore::default())
            }
            Err(e) => Err(AppError::Internal(format!(
                "Impossible de lire {}: {e}",
                self.path.display()
            ))),
        }
    }

    fn save_store(&self, store: &DailyReportsStore) -> Result<(), AppError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                AppError::Internal(format!("Impossible de créer {}: {e}", parent.display()))
            })?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(store)
            .map_err(|e| AppError::Internal(format!("Sérialisation JSON impossible: {e}")))?;
        std::fs::write(&tmp, json).map_err(|e| {
            AppError::Internal(format!("Écriture impossible {}: {e}", tmp.display()))
        })?;
        std::fs::rename(&tmp, &self.path).map_err(|e| {
            AppError::Internal(format!("Renommage impossible {}: {e}", self.path.display()))
        })?;
        Ok(())
    }
}
