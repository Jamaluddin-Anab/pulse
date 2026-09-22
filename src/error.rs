use std::io::Error;

use thiserror::Error;

#[derive(Error, Debug)]
pub(super) enum AppError {
    #[error("can not initialize logging: {0}")]
    InitializeLogging(Box<dyn std::error::Error + Send + Sync>),
    #[error("can not read Config file: {0}")]
    ReadConfig(Error),
    #[error("can not parse config: {0}")]
    ParseConfig(toml::de::Error),
}
