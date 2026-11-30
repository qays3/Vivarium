use crate::api::{router, ApiState};
use crate::assets;
use crate::auth::SessionToken;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use vivarium_core::Orchestrator;

#[derive(Debug, thiserror::Error)]
pub enum WebError {
    #[error("binding to {0} needs the explicit expose flag")]
    ExposeNotAcknowledged(IpAddr),
    #[error("exposing the interface is forbidden by the configuration")]
    ExposeForbidden,
    #[error("cannot bind {addr}: {source}")]
    Bind { addr: SocketAddr, source: std::io::Error },
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone)]
pub struct WebOptions {
    pub bind: IpAddr,
    pub port: u16,
    pub open_browser: bool,
    pub read_only: bool,
    pub expose_acknowledged: bool,
    pub expose_allowed_by_config: bool,
    pub token: Option<String>,
}

impl Default for WebOptions {
    fn default() -> Self {
        Self {
            bind: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 0,
            open_browser: true,
            read_only: false,
            expose_acknowledged: false,
            expose_allowed_by_config: false,
            token: None,
        }
    }
}

pub struct WebServer {
    options: WebOptions,
    token: SessionToken,
    state: Arc<ApiState>,
}

impl WebServer {
    pub fn new(orchestrator: Arc<Orchestrator>, options: WebOptions) -> Result<Self, WebError> {
        if !options.bind.is_loopback() {
            if !options.expose_allowed_by_config {
                return Err(WebError::ExposeForbidden);
            }
            if !options.expose_acknowledged {
                return Err(WebError::ExposeNotAcknowledged(options.bind));
            }
        }
        let token = match options.token.clone() {
            Some(fixed) => SessionToken::fixed(fixed),
            None => SessionToken::mint(),
        };
        let state = Arc::new(ApiState { orchestrator, read_only: options.read_only });
        Ok(Self { options, token, state })
    }

    pub fn token(&self) -> &SessionToken {
        &self.token
    }

    pub fn router(&self) -> Router {
        router(self.state.clone()).fallback(get(static_files))
    }

    pub async fn serve(self) -> Result<(), WebError> {
        let addr = SocketAddr::new(self.options.bind, self.options.port);
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|source| WebError::Bind { addr, source })?;
        let local = listener.local_addr()?;
        let url = format!("http://{local}/?token={}", self.token.as_str());
        tracing::info!(%local, "web interface listening");
        if self.options.open_browser {
            let _ = opener_open(&url);
        } else {
            println!("{url}");
        }
        axum::serve(listener, self.router()).await?;
        Ok(())
    }
}

async fn static_files(request: Request) -> Response {
    let path = request.uri().path().to_string();
    if path.starts_with("/api/") {
        return (StatusCode::NOT_FOUND, "unknown endpoint").into_response();
    }
    assets::serve(&path)
}

fn opener_open(url: &str) -> std::io::Result<()> {
    let _ = url;
    Ok(())
}
