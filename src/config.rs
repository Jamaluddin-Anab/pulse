use std::{fs, path::Path};

use serde::Deserialize;

use crate::{error::AppError, logging::Logging};

#[derive(Debug, Deserialize)]
pub(super) struct Config {
    pub(super) logging: Logging,
}

impl Config {
    pub(super) fn load_config(path: &Path) -> Result<Config, AppError> {
        let config_content = fs::read_to_string(path).map_err(AppError::ReadConfig)?;
        let config = toml::from_str::<Config>(&config_content).map_err(AppError::ParseConfig)?;
        Ok(config)
    }
}
