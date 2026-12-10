use serde::{Deserialize, Serialize};

use super::keys::IntermediateCert;
use super::perms::Perms;
use super::registration::Meta;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedLicence {
    pub token: String,
    pub intermediate_cert: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedLicence {
    pub claims: Claims,
    pub cert: IntermediateCert,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    pub v: u8,
    pub lic: String,
    pub sub: String,
    pub perms: Perms,
    pub iat: u64,
    pub exp: u64,
    pub lease_until: u64,
    pub nonce: String,
    #[serde(default, skip_serializing_if = "Meta::is_empty")]
    pub meta: Meta,
}
