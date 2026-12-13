pub(crate) mod listener;
pub(super) mod protocol;
pub(super) mod state;

use crate::error::AppError;
use crate::server::listener::Listener;

use serde::Deserialize;
use std::net::TcpListener;
use tracing::info;

#[derive(Debug, Deserialize)]
pub(crate) struct Server {
    pub(crate) host: String,
    pub(crate) port: u16,
}

impl Server {
    pub(crate) fn start_server(server: &Server) -> Result<(), AppError> {
        let addr = format!("{}:{}", server.host, server.port);
        let listener = TcpListener::bind(&addr).map_err(AppError::ServerBinding)?;
        info!("server listening on {}", &addr);
        let (mut listener, _shutdown_sender) = Listener::init(listener);
        listener.start_listening()
    }
}
