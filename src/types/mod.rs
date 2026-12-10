mod config;
mod db;
mod error;
mod fingerprint;
mod keys;
mod licence;
mod perms;
mod registration;
mod requests;
mod service;

pub use config::Config;
pub use error::{EngineError, LicenceError};
pub use fingerprint::Fingerprint;
pub use keys::{IntermediateCert, KeyPairHex};
pub use licence::{Claims, SignedLicence, VerifiedLicence};
pub use perms::Perms;
pub use registration::{Meta, Registration, Status};
pub use requests::{ActivateRequest, HeartbeatResult, RegisterRequest};
pub use service::LicenceService;

pub(crate) use db::Db;
pub(crate) use error::SignedBlobError;
pub(crate) use registration::StoredLicence;
