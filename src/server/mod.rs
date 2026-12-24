pub(crate) mod listener;
pub(super) mod protocol;
pub(super) mod state;

use crate::error::AppError;
use crate::server::listener::Listener;

use serde::Deserialize;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;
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
        let (mut listener, shutdown_sender) = Listener::init(listener);
        let server_thread = thread::spawn(move || listener.start_listening());

        // Temporarily wait while the server runs.
        thread::sleep(Duration::from_secs(60));

        // Request shutdown.
        shutdown_sender
            .send(())
            .map_err(|_| AppError::NonBlockChange)?;

        // Wait for the server to finish.
        let _ = server_thread.join();
        Ok(())
    }
}
