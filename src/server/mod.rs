#![allow(dead_code)]

pub(crate) mod listener;
pub(super) mod protocol;
pub(super) mod state;

use crate::error::AppError;
use crate::server::listener::Listener;

use serde::Deserialize;
use std::net::TcpListener;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use tracing::{error, info};

#[derive(Debug, Deserialize)]
pub(crate) struct Server {
    pub(crate) host: String,
    pub(crate) port: u16,
}

pub(crate) struct ServerManager {
    shutdown_sender: Sender<()>,
    server_thread: JoinHandle<Result<(), AppError>>,
}

impl ServerManager {
    pub(crate) fn start(server: &Server) -> Result<Self, AppError> {
        let addr = format!("{}:{}", server.host, server.port);
        let listener = TcpListener::bind(&addr).map_err(AppError::ServerBinding)?;
        info!("server listening on {}", &addr);

        let (shutdown_sender, shutdown_receiver) = mpsc::channel::<()>();

        let mut listener = Listener::init(listener, shutdown_receiver);

        let server_thread = thread::Builder::new()
            .spawn(move || listener.start_listening())
            .map_err(AppError::CeatingListenerThread)?;

        Ok(Self {
            shutdown_sender,
            server_thread,
        })
    }

    pub(crate) fn shutdown(self) -> Result<(), AppError> {
        let signal_result = self
            .shutdown_sender
            .send(())
            .map_err(AppError::SendingShutdownSignal);

        match self.server_thread.join() {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                return Err(err);
            }
            Err(err) => {
                error!("thread error: {err:?}");
                return Err(AppError::JoiningListenerThread);
            }
        };

        signal_result
    }
}
