use serde::{Deserialize, Serialize};
use vivarium_intel::{Indicator, IntelResult};
use vivarium_triage::TriageReport;

#[derive(Debug, thiserror::Error)]
pub enum ReportError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("unknown report format: {0}")]
    UnknownFormat(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Clean,
    Suspicious,
    Malicious,
    Inconclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    DroppedFile,
    MemoryDump,
    Pcapng,
    DiskDiff,
    Screenshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub kind: ArtifactKind,
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvasionFinding {
    pub check: String,
    pub evidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub job: String,
    pub lab: String,
    pub profile: String,
    pub started_at: String,
    pub finished_at: String,
    pub triage: TriageReport,
    pub verdict: Verdict,
    pub event_count: u64,
    pub indicators: Vec<Indicator>,
    pub intel: Vec<IntelResult>,
    pub artifacts: Vec<Artifact>,
    pub evasion_suspected: Vec<EvasionFinding>,
    pub attack: Vec<String>,
}
