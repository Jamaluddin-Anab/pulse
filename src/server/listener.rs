use crate::error::AppError;
use std::net::TcpListener;
use tracing::info;

pub(super) struct Listener {
    listener: TcpListener,
}

impl Listener {
    pub(super) fn init(listener: TcpListener) -> Self {
        Self { listener }
    }

    pub(super) fn start_listening(&self) -> Result<(), AppError> {
        for stream in self.listener.incoming() {
            let stream = stream.map_err(AppError::StreamAccept)?;
            let addr = stream.peer_addr().map_err(AppError::ClientInfo)?;
            info!(%addr, " client connected");
        }
        Ok(())
    }
}
