use std::io;

/// Errors produced by the core.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("invalid format: {0}")]
    Format(String),

    #[error("invalid key: {0}")]
    Key(String),

    #[error("signature verification failed")]
    Signature,

    #[error("protected value was tampered with")]
    Tampered,

    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Format(e.to_string())
    }
}

impl From<walkdir::Error> for Error {
    fn from(e: walkdir::Error) -> Self {
        Error::Io(io::Error::from(e))
    }
}

pub type Result<T> = std::result::Result<T, Error>;
