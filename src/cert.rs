use crate::crypto::{open_signed, sign_detached};
use crate::types::{IntermediateCert, LicenceError, SignedBlobError};

pub const CERT_VERSION: u8 = 1;

pub fn sign_cert(
    cert: &IntermediateCert,
    root_signing_key_hex: &str,
) -> Result<String, LicenceError> {
    let body = serde_json::to_vec(cert).map_err(|_| LicenceError::Malformed)?;
    sign_detached(&body, root_signing_key_hex)
}

pub fn verify_cert(
    signed_cert: &str,
    root_verifying_key_hex: &str,
    now_unix: u64,
) -> Result<IntermediateCert, LicenceError> {
    let body = open_signed(signed_cert, root_verifying_key_hex).map_err(|e| match e {
        SignedBlobError::Malformed => LicenceError::Malformed,
        SignedBlobError::BadSignature => LicenceError::BadCertSignature,
    })?;
    let cert: IntermediateCert =
        serde_json::from_slice(&body).map_err(|_| LicenceError::Malformed)?;
    if cert.v != CERT_VERSION {
        return Err(LicenceError::UnsupportedCertVersion(cert.v));
    }
    if now_unix >= cert.exp {
        return Err(LicenceError::CertExpired);
    }
    Ok(cert)
}
