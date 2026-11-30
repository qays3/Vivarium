use crate::indicator::Indicator;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceName {
    MalwareBazaar,
    ThreatFox,
    Urlhaus,
    Otx,
    VirusTotal,
    HybridAnalysis,
    Misp,
}

#[derive(Debug, thiserror::Error)]
pub enum IntelError {
    #[error("no key configured for {0:?}")]
    MissingKey(SourceName),
    #[error("rate limit reached for {0:?}")]
    RateLimited(SourceName),
    #[error("source {0:?} is offline in this run")]
    Offline(SourceName),
    #[error("source {from:?} failed: {reason}")]
    Failed { from: SourceName, reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntelResult {
    pub source: SourceName,
    pub indicator: Indicator,
    pub verdict: Option<String>,
    pub tags: Vec<String>,
    pub observed_at: String,
    pub raw: serde_json::Value,
}

pub trait IntelSource: Send + Sync {
    fn name(&self) -> SourceName;
    fn supports(&self, indicator: &Indicator) -> bool;
    fn lookup(&self, indicator: &Indicator) -> Result<IntelResult, IntelError>;
}
