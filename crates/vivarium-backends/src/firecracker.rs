use crate::driver::{AgentChannel, BackendDriver, BackendError, LabHandle, LabSpec};

#[derive(Debug, Default)]
pub struct FirecrackerBackend;

impl BackendDriver for FirecrackerBackend {
    fn name(&self) -> &'static str {
        "firecracker"
    }

    fn available(&self) -> bool {
        which("firecracker")
    }

    fn create(&self, _spec: &LabSpec) -> Result<LabHandle, BackendError> {
        if !self.available() {
            return Err(BackendError::Unavailable("firecracker"));
        }
        Err(BackendError::NotImplemented { backend: "firecracker" })
    }

    fn snapshot(&self, _lab: &LabHandle, _name: &str) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "firecracker" })
    }

    fn revert(&self, _lab: &LabHandle, _name: &str) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "firecracker" })
    }

    fn start(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "firecracker" })
    }

    fn stop(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "firecracker" })
    }

    fn destroy(&self, _lab: &LabHandle) -> Result<(), BackendError> {
        Err(BackendError::NotImplemented { backend: "firecracker" })
    }

    fn channel(&self, _lab: &LabHandle) -> Result<Box<dyn AgentChannel>, BackendError> {
        Err(BackendError::NotImplemented { backend: "firecracker" })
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
