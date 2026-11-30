use crate::capture::CaptureHandle;
use crate::services::RuleSet;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use vivarium_profile::NetworkMode;

#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    #[error("passthrough mode was requested without the explicit acknowledgement flag")]
    PassthroughNotAcknowledged,
    #[error("passthrough mode is forbidden by the configuration")]
    PassthroughForbidden,
    #[error("service {0} is not implemented yet")]
    NotImplemented(&'static str),
    #[error("cannot bind {addr}: {source}")]
    Bind { addr: SocketAddr, source: std::io::Error },
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceKind {
    Dns,
    Http,
    Https,
    Smtp,
    Imap,
    Pop3,
    Ftp,
    Tftp,
    Irc,
    Catchall,
}

impl ServiceKind {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name.to_ascii_lowercase().as_str() {
            "dns" => Self::Dns,
            "http" => Self::Http,
            "https" => Self::Https,
            "smtp" => Self::Smtp,
            "imap" => Self::Imap,
            "pop3" => Self::Pop3,
            "ftp" => Self::Ftp,
            "tftp" => Self::Tftp,
            "irc" => Self::Irc,
            "catchall" => Self::Catchall,
            _ => return None,
        })
    }

    pub fn default_port(self) -> u16 {
        match self {
            Self::Dns => 53,
            Self::Http => 80,
            Self::Https => 443,
            Self::Smtp => 25,
            Self::Imap => 143,
            Self::Pop3 => 110,
            Self::Ftp => 21,
            Self::Tftp => 69,
            Self::Irc => 6667,
            Self::Catchall => 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GatewayConfig {
    pub mode: NetworkMode,
    pub address: IpAddr,
    pub services: Vec<ServiceKind>,
    pub allow: Vec<String>,
    pub tls_intercept: bool,
    pub capture_to: Option<PathBuf>,
    pub rules: RuleSet,
    pub passthrough_acknowledged: bool,
    pub passthrough_allowed_by_config: bool,
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            mode: NetworkMode::Isolated,
            address: IpAddr::V4(Ipv4Addr::new(10, 66, 0, 1)),
            services: vec![
                ServiceKind::Dns,
                ServiceKind::Http,
                ServiceKind::Https,
                ServiceKind::Catchall,
            ],
            allow: Vec::new(),
            tls_intercept: true,
            capture_to: None,
            rules: RuleSet::default(),
            passthrough_acknowledged: false,
            passthrough_allowed_by_config: false,
        }
    }
}

pub struct Gateway {
    config: GatewayConfig,
    capture: Option<CaptureHandle>,
}

impl Gateway {
    pub fn new(config: GatewayConfig) -> Result<Self, GatewayError> {
        if config.mode == NetworkMode::Passthrough {
            if !config.passthrough_allowed_by_config {
                return Err(GatewayError::PassthroughForbidden);
            }
            if !config.passthrough_acknowledged {
                return Err(GatewayError::PassthroughNotAcknowledged);
            }
        }
        Ok(Self { config, capture: None })
    }

    pub fn config(&self) -> &GatewayConfig {
        &self.config
    }

    pub async fn start(&mut self) -> Result<(), GatewayError> {
        if let Some(path) = self.config.capture_to.clone() {
            self.capture = Some(CaptureHandle::start(path)?);
        }
        for service in self.config.services.clone() {
            tracing::info!(service = ?service, port = service.default_port(), "service pending");
        }
        Ok(())
    }

    pub async fn stop(&mut self) -> Result<(), GatewayError> {
        if let Some(capture) = self.capture.take() {
            capture.stop()?;
        }
        Ok(())
    }

    pub fn resolves_locally(&self, host: &str) -> bool {
        match self.config.mode {
            NetworkMode::Isolated => true,
            NetworkMode::Passthrough => false,
            NetworkMode::Controlled => !self.config.allow.iter().any(|a| a == host),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passthrough_needs_both_switches() {
        let config = GatewayConfig { mode: NetworkMode::Passthrough, ..Default::default() };
        assert!(Gateway::new(config).is_err());
    }

    #[test]
    fn controlled_mode_fakes_everything_not_allowed() {
        let config = GatewayConfig {
            mode: NetworkMode::Controlled,
            allow: vec!["update.example".into()],
            ..Default::default()
        };
        let gateway = Gateway::new(config).unwrap();
        assert!(!gateway.resolves_locally("update.example"));
        assert!(gateway.resolves_locally("gate.example"));
    }
}
