use std::{path::Path, sync::mpsc};

use crate::{cli::Args, config::Config, error::AppError, logging::Logging, server::ServerManager};

pub(super) struct App;

impl App {
    pub(super) fn run(args: Args) -> Result<(), AppError> {
        let config = Self::load_config(&args)?;
        Self::initialize_logging(&config)?;

        let server_manager = ServerManager::start(&config.server)?;

        let (tx, rx) = mpsc::channel::<()>();
        ctrlc::set_handler(move || {
            let _ = tx.send(());
        })
        .map_err(AppError::CtrlCHandler)?;
        rx.recv().map_err(AppError::CtrlCReceiver)?;

        server_manager.shutdown()?;

        Ok(())
    }

    fn load_config(args: &Args) -> Result<Config, AppError> {
        let path = args.config.as_deref().unwrap_or(Path::new("config.toml"));
        Config::load_config(path)
    }

    fn initialize_logging(config: &Config) -> Result<(), AppError> {
        Logging::initialize_logging(config)
    }
}
