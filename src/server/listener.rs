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
    sync::{Arc, Mutex},
    thread,
};
use tracing::{error, info};

pub(super) struct Listener {
    listener: TcpListener,
    server_state: Arc<Mutex<ServerState>>,
}

impl Listener {
    pub(super) fn init(listener: TcpListener) -> Self {
        Self {
            listener,
            server_state: Arc::new(Mutex::new(ServerState::new())),
        }
    }

    pub(super) fn start_listening(&mut self) -> Result<(), AppError> {
        loop {
            let (stream, socket_addr) = self.listener.accept().map_err(AppError::StreamAccept)?;

            match self.server_state.lock() {
                Ok(mut server_state) => {
                    server_state.add_accepted_client()?;
                    info!("accepted clients: {}", server_state.get_accepted_clients());

                    server_state.add_active_client()?;
                    info!("active clients: {}", server_state.get_active_clients());
                }
                Err(err) => return Err(AppError::LockError(err.to_string())),
            };

            let clone_server_state = Arc::clone(&self.server_state);

            thread::spawn(move || {
                if let Err(err) = Self::handle_client(stream, socket_addr, clone_server_state) {
                    error!(%socket_addr, "client error: {err:?}");
                }
            });
        }
    }

    fn handle_client(
        mut stream: TcpStream,
        addr: SocketAddr,
        server_state: Arc<Mutex<ServerState>>,
    ) -> Result<(), AppError> {
        struct ActiveClientGuard(Arc<Mutex<ServerState>>);
        impl Drop for ActiveClientGuard {
            fn drop(&mut self) {
                match self.0.lock() {
                    Ok(mut state) => match state.remove_active_client() {
                        Ok(()) => info!("active clients: {}", state.get_active_clients()),
                        Err(err) => error!("failed to remove active client: {err}"),
                    },
                    Err(err) => error!("lock error: {err:?}"),
                }
            }
        }
        let _guard = ActiveClientGuard(server_state.clone());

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

            match server_state.lock() {
                Ok(mut server_state) => {
                    server_state.add_request_processed()?;
                    info!(
                        "processed request: {}",
                        server_state.get_request_processed()
                    );
                }
                Err(err) => return Err(AppError::LockError(err.to_string())),
            };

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
