use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use vivarium_profile::NetworkMode;

#[derive(Debug, thiserror::Error)]
pub enum JobError {
    #[error(transparent)]
    Triage(#[from] vivarium_triage::TriageError),
    #[error(transparent)]
    Profile(#[from] vivarium_profile::ProfileError),
    #[error(transparent)]
    Backend(#[from] vivarium_backends::BackendError),
    #[error(transparent)]
    Gateway(#[from] vivarium_net::GatewayError),
    #[error(transparent)]
    Report(#[from] vivarium_report::ReportError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("the run exceeded the configured limit of {0} seconds")]
    Timeout(u32),
    #[error("the lab could not be reverted and was quarantined")]
    RevertFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Queued,
    Triaging,
    StaticDone,
    LabCreating,
    Monitoring,
    Running,
    Degraded,
    Collecting,
    Reverting,
    Reporting,
    Done,
    Failed,
    Quarantined,
}

impl JobState {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Quarantined)
    }

    pub fn can_follow(self, next: Self) -> bool {
        use JobState::*;
        match self {
            Queued => matches!(next, Triaging | Failed),
            Triaging => matches!(next, StaticDone | LabCreating | Failed),
            StaticDone => matches!(next, Reporting | Failed),
            LabCreating => matches!(next, Monitoring | Failed),
            Monitoring => matches!(next, Running | Failed),
            Running => matches!(next, Collecting | Degraded | Failed),
            Degraded => matches!(next, Collecting | Failed),
            Collecting => matches!(next, Reverting),
            Reverting => matches!(next, Reporting | Quarantined),
            Reporting => matches!(next, Done | Failed),
            Done | Failed | Quarantined => false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RunOptions {
    pub sample: PathBuf,
    pub profile: Option<String>,
    pub triage_only: bool,
    pub shell: bool,
    pub timeout_s: Option<u32>,
    pub sample_args: Option<String>,
    pub entry: Option<String>,
    pub yara_dir: Option<PathBuf>,
    pub net: Option<NetworkMode>,
    pub allow: Vec<String>,
    pub intel: Option<bool>,
    pub offline: bool,
    pub upload: bool,
    pub keep: bool,
    pub reports: Vec<String>,
    pub out: Option<PathBuf>,
    pub lab: Option<String>,
    pub passthrough_acknowledged: bool,
}

impl RunOptions {
    pub fn new(sample: impl Into<PathBuf>) -> Self {
        Self {
            sample: sample.into(),
            profile: None,
            triage_only: false,
            shell: false,
            timeout_s: None,
            sample_args: None,
            entry: None,
            yara_dir: None,
            net: None,
            allow: Vec::new(),
            intel: None,
            offline: false,
            upload: false,
            keep: false,
            reports: vec!["md".into(), "json".into()],
            out: None,
            lab: None,
            passthrough_acknowledged: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub state: JobState,
    pub sample: String,
    pub profile: Option<String>,
    pub lab: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Job {
    pub fn new(sample: impl Into<String>) -> Self {
        let now = now_rfc3339();
        Self {
            id: format!("job-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]),
            state: JobState::Queued,
            sample: sample.into(),
            profile: None,
            lab: None,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    pub fn advance(&mut self, next: JobState) -> bool {
        if self.state.can_follow(next) {
            self.state = next;
            self.updated_at = now_rfc3339();
            true
        } else {
            false
        }
    }
}

fn now_rfc3339() -> String {
    use time::format_description::well_known::Rfc3339;
    time::OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_cannot_skip_the_lab() {
        let mut job = Job::new("sha256:abc");
        assert!(job.advance(JobState::Triaging));
        assert!(!job.advance(JobState::Running));
    }

    #[test]
    fn collecting_always_reaches_reverting() {
        assert!(JobState::Collecting.can_follow(JobState::Reverting));
        assert!(!JobState::Collecting.can_follow(JobState::Done));
    }
}
