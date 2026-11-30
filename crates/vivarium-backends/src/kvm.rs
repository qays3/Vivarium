use crate::driver::{AgentChannel, BackendDriver, BackendError, LabHandle, LabSpec};

#[derive(Debug, Default)]
pub struct KvmBackend;

impl BackendDriver for KvmBackend {
    fn name(&self) -> &'static str {
        "kvm"
    }

    fn available(&self) -> bool {
        which("virsh")
    }

    fn create(&self, _spec: &LabSpec) -> Result<LabHandle, BackendError> {
        if !self.available() {
            return Err(BackendError::Unavailable("kvm"));
        }
        Err(BackendError::NotImplemented { backend: "kvm" })
    }

    fn snapshot(&self, _lab: &LabHandle, _name: &str) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "kvm" })
    }

    fn revert(&self, _lab: &LabHandle, _name: &str) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "kvm" })
    }

    fn start(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "kvm" })
    }

    fn stop(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "kvm" })
    }

    fn destroy(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "kvm" })
    }

    fn channel(&self, _lab: &LabHandle) -> Result<Box<dyn AgentChannel>, BackendError> {
        Err(BackendError::NotImplemented { backend: "kvm" })
    }
}

fn which(binary: &str) -> bool {
    let var = if cfg!(windows) { "Path" } else { "PATH" };
    let sep = if cfg!(windows) { ';' } else { ':' };
    std::env::var_os(var)
        .map(|paths| {
            paths.to_string_lossy().split(sep).any(|dir| {
                let base = std::path::Path::new(dir).join(binary);
                base.exists() || base.with_extension("exe").exists()
            })
        })
        .unwrap_or(false)
}
