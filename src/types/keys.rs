use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntermediateCert {
    pub v: u8,
    pub kid: String,
    pub pubkey: String,
    pub iat: u64,
    pub exp: u64,
}

pub struct KeyPairHex {
    pub signing_key: String,
    pub verifying_key: String,
}
