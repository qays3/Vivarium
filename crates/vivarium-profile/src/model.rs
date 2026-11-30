use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("cannot read the profile: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot parse the profile: {0}")]
    Parse(#[from] serde_yaml::Error),
    #[error("profile {0} was not found")]
    NotFound(String),
    #[error("profile {name} is invalid: {reason}")]
    Invalid { name: String, reason: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GuestOs {
    Windows,
    Linux,
    Android,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    Auto,
    Gvisor,
    Kata,
    Firecracker,
    Kvm,
    Hyperv,
    QemuWhpx,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkMode {
    #[default]
    Isolated,
    Controlled,
    Passthrough,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resources {
    pub cpus: u8,
    pub memory_mb: u32,
    #[serde(default)]
    pub disk_gb: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSpec {
    #[serde(default)]
    pub mode: NetworkMode,
    #[serde(default)]
    pub services: Vec<String>,
    #[serde(default)]
    pub tls_intercept: bool,
    #[serde(default)]
    pub allow: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Monitors {
    #[serde(default)]
    pub network: bool,
    #[serde(default)]
    pub process: bool,
    #[serde(default)]
    pub file: bool,
    #[serde(default)]
    pub registry: bool,
    #[serde(default)]
    pub syscalls: bool,
    #[serde(default)]
    pub persistence_diff: bool,
    #[serde(default)]
    pub memory_dump_on_exit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Simulator {
    pub profile: String,
    #[serde(default)]
    pub duration_s: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timeouts {
    #[serde(default = "default_run")]
    pub run_s: u32,
    #[serde(default = "default_boot")]
    pub boot_s: u32,
}

fn default_run() -> u32 {
    300
}

fn default_boot() -> u32 {
    90
}

impl Default for Timeouts {
    fn default() -> Self {
        Self { run_s: default_run(), boot_s: default_boot() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub os: GuestOs,
    #[serde(default = "default_backend")]
    pub backend: Backend,
    pub resources: Resources,
    pub network: NetworkSpec,
    #[serde(default)]
    pub monitors: Monitors,
    #[serde(default)]
    pub simulator: Option<Simulator>,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub timeouts: Timeouts,
    #[serde(default)]
    pub snapshot: Option<String>,
}

fn default_backend() -> Backend {
    Backend::Auto
}

impl Profile {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ProfileError> {
        let raw = std::fs::read_to_string(path)?;
        let profile: Profile = serde_yaml::from_str(&raw)?;
        profile.validate()?;
        Ok(profile)
    }

    pub fn load_named(dir: impl AsRef<Path>, name: &str) -> Result<Self, ProfileError> {
        let path = dir.as_ref().join(format!("{name}.yaml"));
        if !path.exists() {
            return Err(ProfileError::NotFound(name.to_string()));
        }
        Self::load(path)
    }

    pub fn list(dir: impl AsRef<Path>) -> Result<Vec<String>, ProfileError> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "yaml" || e == "yml") {
                if let Some(stem) = path.file_stem() {
                    names.push(stem.to_string_lossy().to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub fn validate(&self) -> Result<(), ProfileError> {
        if self.resources.cpus == 0 {
            return Err(ProfileError::Invalid {
                name: self.name.clone(),
                reason: "cpus must be at least 1".into(),
            });
        }
        if self.os == GuestOs::Windows && matches!(self.backend, Backend::Gvisor | Backend::Kata) {
            return Err(ProfileError::Invalid {
                name: self.name.clone(),
                reason: "a Windows guest needs a full virtual machine backend".into(),
            });
        }
        Ok(())
    }

    pub fn effective_backend(&self, host_is_windows: bool) -> Backend {
        match (self.backend, self.os) {
            (Backend::Auto, GuestOs::Linux) if !host_is_windows => Backend::Gvisor,
            (Backend::Auto, GuestOs::Linux) => Backend::Hyperv,
            (Backend::Auto, _) if host_is_windows => Backend::Hyperv,
            (Backend::Auto, _) => Backend::Kvm,
            (explicit, _) => explicit,
        }
    }
}
