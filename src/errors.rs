use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("user not found")]
    NotFound,
    #[error("system error while getting the usermane, return code: {0}")]
    SystemError(i32),
}

#[derive(Debug, Error)]
pub enum LogoError {
    #[error("failed to load logo from file")]
    FailedToLoad,
    #[error("failed to find config dir")]
    FailedToFindConfigDir,
}
