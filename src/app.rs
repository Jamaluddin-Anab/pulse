use std::{path::Path, thread, time::Duration};

use crate::{cli::Args, config::Config, error::AppError, logging::Logging, server::ServerManager};

pub(super) struct App;

impl App {
    pub(super) fn run(args: Args) -> Result<(), AppError> {
        let config = Self::load_config(&args)?;
        Self::initialize_logging(&config)?;

        let server_manager = ServerManager::start(&config.server)?;
        thread::sleep(Duration::from_secs(60));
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
