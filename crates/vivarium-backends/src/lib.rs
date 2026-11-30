mod driver;
mod firecracker;
mod gvisor;
mod hyperv;
mod kata;
mod kvm;

pub use driver::{
    AgentChannel, BackendDriver, BackendError, LabHandle, LabSpec, LabState, Message,
};
pub use firecracker::FirecrackerBackend;
pub use gvisor::GvisorBackend;
pub use hyperv::HypervBackend;
pub use kata::KataBackend;
pub use kvm::KvmBackend;

use vivarium_profile::Backend;

pub fn driver_for(backend: Backend) -> Result<Box<dyn BackendDriver>, BackendError> {
    match backend {
        Backend::Gvisor => Ok(Box::new(GvisorBackend)),
        Backend::Kata => Ok(Box::new(KataBackend)),
        Backend::Firecracker => Ok(Box::new(FirecrackerBackend)),
        Backend::Kvm => Ok(Box::new(KvmBackend)),
        Backend::Hyperv | Backend::QemuWhpx => Ok(Box::new(HypervBackend)),
        Backend::Auto => Err(BackendError::Unresolved),
    }
}
