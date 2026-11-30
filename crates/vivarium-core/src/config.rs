use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub workdir: String,
    pub log_level: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self { workdir: String::new(), log_level: "info".into() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NetworkConfig {
    pub default_mode: String,
    pub subnet: String,
    pub capture: bool,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self { default_mode: "isolated".into(), subnet: "10.66.0.0/24".into(), capture: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct IntelConfig {
    pub enabled: bool,
    pub cache_ttl_hours: i64,
    pub virustotal_key: String,
    pub otx_key: String,
    pub abusech_auth_key: String,
    pub hybrid_analysis_key: String,
}

impl Default for IntelConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            cache_ttl_hours: 24,
            virustotal_key: String::new(),
            otx_key: String::new(),
            abusech_auth_key: String::new(),
            hybrid_analysis_key: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WebConfig {
    pub enabled: bool,
    pub bind: IpAddr,
    pub port: u16,
    pub open_browser: bool,
    pub read_only: bool,
}

impl Default for WebConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            bind: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 0,
            open_browser: true,
            read_only: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SafetyConfig {
    pub allow_passthrough: bool,
    pub allow_expose_web: bool,
    pub max_run_seconds: u32,
    pub auto_revert: bool,
}

impl Default for SafetyConfig {
    fn default() -> Self {
        Self {
            allow_passthrough: false,
            allow_expose_web: false,
            max_run_seconds: 900,
            auto_revert: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub network: NetworkConfig,
    pub intel: IntelConfig,
    pub web: WebConfig,
    pub safety: SafetyConfig,
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety_defaults_are_closed() {
        let config = Config::default();
        assert!(!config.safety.allow_passthrough);
        assert!(!config.safety.allow_expose_web);
        assert!(config.safety.auto_revert);
    }

    #[test]
    fn config_sections_are_read() {
        let raw = "[safety]\nallow_passthrough = true\nmax_run_seconds = 120\n";
        let config: Config = toml::from_str(raw).unwrap();
        assert!(config.safety.allow_passthrough);
        assert_eq!(config.safety.max_run_seconds, 120);
    }
}
