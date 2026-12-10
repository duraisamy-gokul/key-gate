use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LicenceError {
    #[error("token is malformed")]
    Malformed,
    #[error("signature is invalid (not minted by the trusted intermediate key)")]
    BadSignature,
    #[error("intermediate certificate signature is invalid (not issued by the trusted root key)")]
    BadCertSignature,
    #[error("intermediate certificate has expired")]
    CertExpired,
    #[error("intermediate certificate is revoked")]
    CertRevoked,
    #[error("token was issued for a different id")]
    WrongSubject,
    #[error("token has expired")]
    Expired,
    #[error("unsupported token version: {0}")]
    UnsupportedVersion(u8),
    #[error("unsupported certificate version: {0}")]
    UnsupportedCertVersion(u8),
    #[error("key material is invalid")]
    BadKey,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EngineError {
    #[error("id is not registered")]
    NotFound,
    #[error("storage error: {0}")]
    Storage(String),
    #[error("licence error: {0}")]
    Licence(#[from] LicenceError),
}

pub(crate) enum SignedBlobError {
    Malformed,
    BadSignature,
}

impl From<sqlx::Error> for EngineError {
    fn from(e: sqlx::Error) -> Self {
        EngineError::Storage(e.to_string())
    }
}
