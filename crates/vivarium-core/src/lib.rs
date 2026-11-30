mod config;
mod doctor;
mod job;
mod orchestrator;
mod paths;

pub use config::{Config, GeneralConfig, IntelConfig, NetworkConfig, SafetyConfig, WebConfig};
pub use doctor::{doctor, Check, CheckStatus, DoctorReport};
pub use job::{Job, JobError, JobState, RunOptions};
pub use orchestrator::Orchestrator;
pub use paths::Paths;

pub fn list_profiles(
    dir: impl AsRef<std::path::Path>,
) -> Result<Vec<String>, vivarium_profile::ProfileError> {
    vivarium_profile::Profile::list(dir)
}

pub fn rule_store(paths: &Paths) -> vivarium_rules::RuleStore {
    vivarium_rules::RuleStore::new(paths.rules())
}
