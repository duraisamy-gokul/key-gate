use std::collections::BTreeMap;

use super::error::EngineError;

pub type Meta = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Trial,
    Active,
    Inactive,
}

impl Status {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Status::Trial => "trial",
            Status::Active => "active",
            Status::Inactive => "inactive",
        }
    }

    pub(crate) fn parse(s: &str) -> Result<Self, EngineError> {
        match s {
            "trial" => Ok(Status::Trial),
            "active" => Ok(Status::Active),
            "inactive" => Ok(Status::Inactive),
            other => Err(EngineError::Storage(format!(
                "unknown registration status {other:?}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    pub id: String,
    pub status: Status,
    pub created_at: u64,
    pub meta: Meta,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoredLicence {
    pub id: String,
    pub token: String,
    pub perms: u32,
    pub issued_at: u64,
    pub expires_at: u64,
    pub revoked: bool,
    pub meta: Meta,
}
