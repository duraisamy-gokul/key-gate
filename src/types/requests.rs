use super::licence::SignedLicence;
use super::perms::Perms;
use super::registration::{Meta, Status};

pub struct RegisterRequest {
    pub id: String,
    pub meta: Meta,
}

pub struct ActivateRequest {
    pub id: String,
    pub perms: Perms,
    pub validity_secs: u64,
    pub nonce: String,
    pub token_meta: Meta,
}

pub struct HeartbeatResult {
    pub status: Status,
    pub revoked_kids: Vec<String>,
    pub refreshed: Option<SignedLicence>,
}
