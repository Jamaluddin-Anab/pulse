use crate::{
    error::AppError,
    server::{
        protocol::{Response, process_request},
        state::ServerState,
    },
};
use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
};
use tracing::{error, info};

pub(super) struct Listener {
    listener: TcpListener,
    server_state: ServerState,
}

impl Listener {
    pub(super) fn init(listener: TcpListener) -> Self {
        Self {
            listener,
            server_state: ServerState::new(),
        }
    }

    pub(super) fn start_listening(&mut self) -> Result<(), AppError> {
        loop {
            let (mut stream, socket_addr) =
                self.listener.accept().map_err(AppError::StreamAccept)?;

            self.server_state.add_accepted_client()?;
            info!(
                "accepted clients: {}",
                self.server_state.get_accepted_clients()
            );

            self.server_state.add_active_client()?;
            info!("active clients: {}", self.server_state.get_active_clients());

            let result = self.handle_client(&mut stream, socket_addr);

            self.server_state.remove_active_client()?;
            info!("active clients: {}", self.server_state.get_active_clients());

            if let Err(err) = result {
                error!("handle client raise error: {}", err);
            }
        }
    }

    fn handle_client(&mut self, stream: &mut TcpStream, addr: SocketAddr) -> Result<(), AppError> {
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
            self.server_state.add_request_processed()?;
            info!(
                "processed request: {}",
                self.server_state.get_request_processed()
            );

            stream
                .write_all(&response.to_bytes())
                .map_err(AppError::WriteStreamByte)?;

            if response == Response::Bye {
                info!(%addr, "client disconnected");
                break;
            }
        }
        Ok(())
    }
}
