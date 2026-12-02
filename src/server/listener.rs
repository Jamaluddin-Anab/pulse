use crate::{
    error::AppError,
    server::protocol::{Response, process_request},
};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
};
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

            let stream_reader = stream.try_clone().map_err(AppError::StreamClone)?;
            let mut buf_reader = BufReader::new(stream_reader);
            let mut message = String::new();

            loop {
                message.clear();
                let read_bytes = buf_reader
                    .read_line(&mut message)
                    .map_err(AppError::ReadStreamByte)?;

                if read_bytes == 0 {
                    info!(%addr, "client disconnected");
                    break;
                }

                let response = process_request(&message);
                stream
                    .write_all(&response.to_bytes())
                    .map_err(AppError::WriteStreamByte)?;

                if response == Response::Bye {
                    info!(%addr, "client disconnected");
                    break;
                }
            }
        }
        Ok(())
    }
}
