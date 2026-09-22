use serde::Deserialize;
use tracing::Level;

use crate::{config::Config, error::AppError, logging::LogLevel::*};

#[derive(Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub(super) enum LogLevel {
    Info,
    Warning,
    Error,
}

#[derive(Deserialize, Debug)]
pub(super) struct Logging {
    level: LogLevel,
}

impl From<&LogLevel> for Level {
    fn from(value: &LogLevel) -> Self {
        match value {
            Info => Level::INFO,
            Warning => Level::WARN,
            Error => Level::ERROR,
        }
    }
}

impl Logging {
    pub(super) fn initialize_logging(config: &Config) -> Result<(), AppError> {
        tracing_subscriber::fmt()
            .with_level(true)
            .with_target(false)
            .without_time()
            .with_max_level(Level::from(&config.logging.level))
            .try_init()
            .map_err(AppError::InitializeLogging)?;
        Ok(())
    }
}
