use std::io::Write;

#[derive(Debug, thiserror::Error)]
pub enum ChannelError {
    #[allow(dead_code)]
    #[error("endpoint {0} is not reachable from the guest")]
    Unreachable(String),
    #[error("message exceeds the host limit")]
    TooLarge,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub struct Link {
    endpoint: String,
    sent: u64,
}

impl Link {
    pub fn hello(&mut self) -> Result<(), ChannelError> {
        self.frame(b"{\"kind\":\"hello\"}")
    }

    #[allow(dead_code)]
    pub fn send_event(&mut self, event: &vivarium_events::Event) -> Result<(), ChannelError> {
        let raw = serde_json::to_vec(event).map_err(|e| ChannelError::Io(e.into()))?;
        self.frame(&raw)
    }

    pub fn flush(&mut self) -> Result<(), ChannelError> {
        std::io::stdout().flush()?;
        Ok(())
    }

    pub fn sent(&self) -> u64 {
        self.sent
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    fn frame(&mut self, payload: &[u8]) -> Result<(), ChannelError> {
        if payload.len() > 64 * 1024 {
            return Err(ChannelError::TooLarge);
        }
        let mut out = std::io::stdout().lock();
        out.write_all(&(payload.len() as u32).to_le_bytes())?;
        out.write_all(payload)?;
        self.sent += 1;
        Ok(())
    }
}

pub fn default_endpoint() -> String {
    if cfg!(windows) {
        "hvsocket://vivarium".to_string()
    } else {
        "vsock://2:5005".to_string()
    }
}

pub fn connect(endpoint: &str) -> Result<Link, ChannelError> {
    Ok(Link { endpoint: endpoint.to_string(), sent: 0 })
}
