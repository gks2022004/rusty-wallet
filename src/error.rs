use std::fmt;

#[derive(Debug)]
pub enum WalletError {

    Io(std::io::Error),
    WalletAlreadyExists,
    WalletNotFound,
    InvalidSignature,
    SerializationError(String),
    CryptoError(String),
}

impl fmt::Display for WalletError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WalletError::Io(err) => write!(f, "File system error: {}", err),
            WalletError::WalletAlreadyExists => write!(f, "Wallet already exists"),
            WalletError::WalletNotFound => write!(f, "Wallet not found"),
            WalletError::InvalidSignature => write!(f, "Invalid signature"),
            WalletError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            WalletError::CryptoError(msg) => write!(f, "Crypto error: {}", msg),
        }
    }
}

impl std::error::Error for WalletError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WalletError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for WalletError {
    fn from(err: std::io::Error) -> Self {
        WalletError::Io(err)
    }
}

