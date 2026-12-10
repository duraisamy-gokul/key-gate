use crate::crypto::{open_signed, sign_detached};
use crate::types::{Claims, LicenceError, SignedBlobError};

pub const TOKEN_VERSION: u8 = 1;

pub fn sign(claims: &Claims, intermediate_signing_key_hex: &str) -> Result<String, LicenceError> {
    let payload = serde_json::to_vec(claims).map_err(|_| LicenceError::Malformed)?;
    sign_detached(&payload, intermediate_signing_key_hex)
}

pub fn verify(
    token: &str,
    intermediate_verifying_key_hex: &str,
    expected_id: &str,
    now_unix: u64,
) -> Result<Claims, LicenceError> {
    let payload = open_signed(token, intermediate_verifying_key_hex).map_err(|e| match e {
        SignedBlobError::Malformed => LicenceError::Malformed,
        SignedBlobError::BadSignature => LicenceError::BadSignature,
    })?;
    let claims: Claims = serde_json::from_slice(&payload).map_err(|_| LicenceError::Malformed)?;

    if claims.v != TOKEN_VERSION {
        return Err(LicenceError::UnsupportedVersion(claims.v));
    }
    if claims.sub != expected_id {
        return Err(LicenceError::WrongSubject);
    }
    if now_unix >= claims.exp {
        return Err(LicenceError::Expired);
    }
    Ok(claims)
}
