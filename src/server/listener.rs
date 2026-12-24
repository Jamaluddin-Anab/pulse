use crate::{
    error::AppError,
    server::{
        protocol::{Response, process_request},
        state::ServerState,
    },
};
use std::{
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};
use tracing::{error, info};

pub(super) struct Listener {
    listener: TcpListener,
    server_state: Arc<Mutex<ServerState>>,
    shutdown_receiver: Receiver<()>,
    shutdown_signal: Arc<AtomicBool>,
}

impl Listener {
    pub(super) fn init(listener: TcpListener) -> (Self, Sender<()>) {
        let (shutdown_sender, shutdown_receiver) = mpsc::channel::<()>();
        (
            Self {
                listener,
                server_state: Arc::new(Mutex::new(ServerState::new())),
                shutdown_receiver,
                shutdown_signal: Arc::new(AtomicBool::new(false)),
            },
            shutdown_sender,
        )
    }

    pub(super) fn start_listening(&mut self) -> Result<(), AppError> {
        let mut workers: Vec<JoinHandle<Result<(), AppError>>> = Vec::new();
        self.listener
            .set_nonblocking(true)
            .map_err(|_| AppError::NonBlockChange)?;

        let result = loop {
            match self.shutdown_receiver.try_recv() {
                Ok(()) => {
                    self.shutdown_signal.store(true, Ordering::Relaxed);
                    break Ok(());
                }
                Err(TryRecvError::Disconnected) => {
                    self.shutdown_signal.store(true, Ordering::Relaxed);
                    break Ok(());
                }
                Err(TryRecvError::Empty) => {}
            };

            Self::reap_finished_worker(&mut workers);

            let (stream, socket_addr) = match self.listener.accept() {
                Ok((stream, socket_addr)) => (stream, socket_addr),
                Err(ref err) if err.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
                Err(err) => break Err(AppError::StreamAccept(err)),
            };

            match self.server_state.lock() {
                Ok(mut server_state) => {
                    match server_state.add_accepted_client() {
                        Ok(()) => {
                            info!("accepted clients: {}", server_state.get_accepted_clients())
                        }
                        Err(err) => break Err(err),
                    }
                    match server_state.add_active_client() {
                        Ok(()) => info!("active clients: {}", server_state.get_active_clients()),
                        Err(err) => break Err(err),
                    }
                }
                Err(err) => break Err(AppError::LockError(err.to_string())),
            };

            let clone_server_state = Arc::clone(&self.server_state);
            let clone_shutdown_signal = Arc::clone(&self.shutdown_signal);

            match thread::Builder::new().spawn(move || {
                Self::handle_client(
                    stream,
                    socket_addr,
                    clone_server_state,
                    clone_shutdown_signal,
                )
            }) {
                Ok(join_handle) => workers.push(join_handle),

                Err(err) => {
                    match self.server_state.lock() {
                        Ok(mut state) => match state.remove_active_client() {
                            Ok(()) => info!("active clients: {}", state.get_active_clients()),
                            Err(err) => break Err(err),
                        },
                        Err(err) => break Err(AppError::LockError(err.to_string())),
                    }
                    error!("failed to create client thread: {err}");
                }
            }
        };

        Self::reap_finished_worker(&mut workers);
        while !workers.is_empty() {
            let handle = workers.swap_remove(0);
            match handle.join() {
                Ok(Ok(())) => {}
                Ok(Err(err)) => error!("client error: {err}"),
                Err(err) => error!("thread panic: {err:?}"),
            }
        }

        result
    }

    fn handle_client(
        mut stream: TcpStream,
        addr: SocketAddr,
        server_state: Arc<Mutex<ServerState>>,
        shutdown_signal: Arc<AtomicBool>,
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

        (|| -> Result<(), AppError> {
            info!(%addr, "client connected");

            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .map_err(AppError::SetReadTimeOutError)?;
            let stream_reader = stream.try_clone().map_err(AppError::StreamClone)?;
            let mut buf_reader = BufReader::new(stream_reader);
            let mut message = String::new();

            loop {
                if shutdown_signal.load(Ordering::Relaxed) {
                    break;
                }

                let read_bytes = match buf_reader.read_line(&mut message) {
                    Ok(read_bytes) => read_bytes,
                    Err(e)
                        if (e.kind() == io::ErrorKind::WouldBlock
                            || e.kind() == io::ErrorKind::TimedOut) =>
                    {
                        if shutdown_signal.load(Ordering::Relaxed) {
                            break;
                        }
                        continue;
                    }
                    Err(err) => {
                        return Err(AppError::ReadStreamByte(err));
                    }
                };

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

                message.clear();

                if response == Response::Bye {
                    info!(%addr, "client disconnected");
                    break;
                }
            }

            Ok(())
        })()
    }

    fn reap_finished_worker(workers: &mut Vec<JoinHandle<Result<(), AppError>>>) {
        let mut index = workers.len();
        while index > 0 {
            index -= 1;
            if workers[index].is_finished() {
                let handle = workers.swap_remove(index);
                match handle.join() {
                    Ok(Ok(())) => {}
                    Ok(Err(err)) => error!("client error: {err}"),
                    Err(err) => error!("thread panic!: {err:?}"),
                }
            }
        }
    }
}
