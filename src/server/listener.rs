use crate::error::AppError;
use std::{io::Read, net::TcpListener};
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
            let mut stream = stream.map_err(AppError::StreamAccept)?;
            let addr = stream.peer_addr().map_err(AppError::ClientInfo)?;
            info!(%addr, "client connected");

            let mut message = Vec::new();
            let mut buffer = [0; 1024];

            loop {
                let bytes_read = stream.read(&mut buffer).map_err(AppError::ReadStreamByte)?;
                if bytes_read == 0 {
                    break;
                }
                message.extend_from_slice(&buffer[..bytes_read]);
            }

            let received_message = str::from_utf8(&message).map_err(AppError::ConvertUtf8Str)?;
            info!("received message={received_message}");
        }
        Ok(())
    }
}
