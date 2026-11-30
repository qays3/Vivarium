use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub checks: Vec<Check>,
}

impl DoctorReport {
    pub fn ready(&self) -> bool {
        self.checks.iter().all(|c| c.status != CheckStatus::Fail)
    }
}

pub fn doctor() -> DoctorReport {
    let checks = vec![
        check_virtualization(),
        check_runtime("runsc", "gVisor runtime"),
        check_runtime("firecracker", "Firecracker"),
        check_runtime("virsh", "libvirt client"),
        check_privileges(),
    ];
    DoctorReport { checks }
}

fn check_virtualization() -> Check {
    #[cfg(target_os = "linux")]
    {
        let present = std::path::Path::new("/dev/kvm").exists();
        Check {
            name: "virtualization".into(),
            status: if present { CheckStatus::Pass } else { CheckStatus::Fail },
            detail: if present {
                "/dev/kvm is present".into()
            } else {
                "/dev/kvm is missing, enable virtualization in the firmware".into()
            },
        }
    }
    #[cfg(not(target_os = "linux"))]
    Check {
        name: "virtualization".into(),
        status: CheckStatus::Warn,
        detail: "hypervisor presence is not probed on this host yet".into(),
    }
}

fn check_runtime(binary: &str, label: &str) -> Check {
    let found = in_path(binary);
    Check {
        name: label.to_string(),
        status: if found { CheckStatus::Pass } else { CheckStatus::Warn },
        detail: if found {
            format!("{binary} found in PATH")
        } else {
            format!("{binary} not found, backends using it are unavailable")
        },
    }
}

fn check_privileges() -> Check {
    Check {
        name: "privileges".into(),
        status: CheckStatus::Warn,
        detail: "bridge and hypervisor access go through the privileged helper".into(),
    }
}

fn in_path(binary: &str) -> bool {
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
