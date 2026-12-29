use std::{
    io::Error,
    sync::mpsc::{RecvError, SendError},
};
use thiserror::Error;

#[derive(Error, Debug)]
pub(super) enum AppError {
    #[error("can not initialize logging: {0}")]
    InitializeLogging(Box<dyn std::error::Error + Send + Sync>),
    #[error("can not read Config file: {0}")]
    ReadConfig(Error),
    #[error("can not parse config: {0}")]
    ParseConfig(toml::de::Error),
    #[error("can not bind to address: {0}")]
    ServerBinding(Error),
    #[error("can not accept stream: {0}")]
    StreamAccept(Error),
    #[error("can not read from stram: {0}")]
    ReadStreamByte(Error),
    #[error("can not clone stream: {0}")]
    StreamClone(Error),
    #[error("can not write to stream: {0}")]
    WriteStreamByte(Error),
    #[error("can not increase accepted clients")]
    AddingAcceptedClients,
    #[error("can not increase processed request")]
    AddingProcessedRequest,
    #[error("can not increase active clients")]
    AddingActiveClients,
    #[error("can not decrease active clients")]
    RemovingActiveClients,
    #[error("Lock Error: {0}")]
    LockError(String),
    #[error("can not change listener from blocking mode to non-blocking mode")]
    NonBlockChange,
    #[error("can not set read time out for the stream")]
    SetReadTimeOutError(Error),
    #[error("can not create thread for listener")]
    CeatingListenerThread(Error),
    #[error("can not send shutdown signal to listener: {0}")]
    SendingShutdownSignal(SendError<()>),
    #[error("can not join listener thread")]
    JoiningListenerThread,
    #[error("can not set handler to Ctrl+C: {0}")]
    CtrlCHandler(ctrlc::Error),
    #[error("can not recieve Ctrl+C signal: {0}")]
    CtrlCReceiver(RecvError),
}
