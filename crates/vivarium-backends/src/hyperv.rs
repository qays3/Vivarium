use crate::driver::{AgentChannel, BackendDriver, BackendError, LabHandle, LabSpec};

#[derive(Debug, Default)]
pub struct HypervBackend;

impl BackendDriver for HypervBackend {
    fn name(&self) -> &'static str {
        "hyperv"
    }

    fn available(&self) -> bool {
        which("hyperv")
    }

    fn create(&self, _spec: &LabSpec) -> Result<LabHandle, BackendError> {
        if !self.available() {
            return Err(BackendError::Unavailable("hyperv"));
        }
        Err(BackendError::NotImplemented { backend: "hyperv" })
    }

    fn snapshot(&self, _lab: &LabHandle, _name: &str) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "hyperv" })
    }

    fn revert(&self, _lab: &LabHandle, _name: &str) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "hyperv" })
    }

    fn start(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "hyperv" })
    }

    fn stop(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "hyperv" })
    }

    fn destroy(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "hyperv" })
    }

    fn channel(&self, _lab: &LabHandle) -> Result<Box<dyn AgentChannel>, BackendError> {
        Err(BackendError::NotImplemented { backend: "hyperv" })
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
