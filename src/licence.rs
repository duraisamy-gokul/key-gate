use crate::cert::verify_cert;
use crate::token::verify as verify_token;
use crate::types::{LicenceError, SignedLicence, VerifiedLicence};

pub fn verify_licence(
    licence: &SignedLicence,
    root_verifying_key_hex: &str,
    expected_id: &str,
    now_unix: u64,
    revoked_kids: &[String],
) -> Result<VerifiedLicence, LicenceError> {
    let cert = verify_cert(&licence.intermediate_cert, root_verifying_key_hex, now_unix)?;
    if revoked_kids.iter().any(|k| *k == cert.kid) {
        return Err(LicenceError::CertRevoked);
    }
    let claims = verify_token(&licence.token, &cert.pubkey, expected_id, now_unix)?;
    Ok(VerifiedLicence { claims, cert })
}
