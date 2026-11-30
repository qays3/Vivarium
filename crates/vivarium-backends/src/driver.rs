use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use vivarium_profile::Profile;

#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("backend {0} is not available on this host")]
    Unavailable(&'static str),
    #[error("the backend was left as auto and never resolved")]
    Unresolved,
    #[error("backend {backend} is not implemented yet")]
    NotImplemented { backend: &'static str },
    #[error("snapshot {0} was not found")]
    SnapshotMissing(String),
    #[error("the guest never answered on the agent channel")]
    AgentTimeout,
    #[error("host command failed: {0}")]
    Host(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LabState {
    Created,
    Running,
    Stopped,
    Destroyed,
    Quarantined,
}

#[derive(Debug, Clone)]
pub struct LabSpec {
    pub profile: Profile,
    pub workdir: PathBuf,
    pub snapshot: Option<String>,
    pub bridge: String,
}

#[derive(Debug, Clone)]
pub struct LabHandle {
    pub id: String,
    pub state: LabState,
    pub backend: &'static str,
}

impl LabHandle {
    pub fn new(backend: &'static str) -> Self {
        let short = uuid::Uuid::new_v4().simple().to_string()[..4].to_string();
        Self { id: format!("lab-{short}"), state: LabState::Created, backend }
    }
}

#[derive(Debug, Clone)]
pub struct Message {
    pub kind: String,
    pub payload: Vec<u8>,
}

pub trait AgentChannel: Send {
    fn send(&mut self, message: Message) -> Result<(), BackendError>;
    fn recv(&mut self) -> Result<Option<Message>, BackendError>;
    fn close(&mut self) -> Result<(), BackendError>;
}

pub trait BackendDriver: Send {
    fn name(&self) -> &'static str;
    fn available(&self) -> bool;
    fn create(&self, spec: &LabSpec) -> Result<LabHandle, BackendError>;
    fn snapshot(&self, lab: &LabHandle, name: &str) -> Result<(), BackendError>;
    fn revert(&self, lab: &LabHandle, name: &str) -> Result<(), BackendError>;
    fn start(&self, lab: &LabHandle) -> Result<(), BackendError>;
    fn stop(&self, lab: &LabHandle) -> Result<(), BackendError>;
    fn destroy(&self, lab: &LabHandle) -> Result<(), BackendError>;
    fn channel(&self, lab: &LabHandle) -> Result<Box<dyn AgentChannel>, BackendError>;
}
