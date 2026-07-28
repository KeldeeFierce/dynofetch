use std::fs;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("user not found")]
    NotFound,
    #[error("system error while getting the usermane, return code: {0}")]
    SystemError(i32),
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to find config dir")]
    DirError,
    #[error("Failed to read config {0}")]
    ReadError(#[from] std::io::Error),
    #[error("Failed to read config {0}")]
    ParseError(#[from] toml::de::Error),
}

#[derive(Debug, Error)]
pub enum LogoError {
    #[error("failed to find config dir")]
    DirError,
    #[error("Failed to read config {0}")]
    ReadError(#[from] std::io::Error),
    #[error("Failed to read config {0}")]
    ParseError(#[from] toml::de::Error),
}
