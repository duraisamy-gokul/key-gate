use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;

use crate::types::{KeyPairHex, LicenceError, SignedBlobError};

pub fn generate_keypair() -> KeyPairHex {
    let sk = SigningKey::generate(&mut OsRng);
    KeyPairHex {
        signing_key: hex::encode(sk.to_bytes()),
        verifying_key: hex::encode(sk.verifying_key().to_bytes()),
    }
}

pub fn signing_key_from_hex(s: &str) -> Result<SigningKey, LicenceError> {
    let bytes: [u8; 32] = hex::decode(s)
        .map_err(|_| LicenceError::BadKey)?
        .try_into()
        .map_err(|_| LicenceError::BadKey)?;
    Ok(SigningKey::from_bytes(&bytes))
}

pub fn verifying_key_from_hex(s: &str) -> Result<VerifyingKey, LicenceError> {
    let bytes: [u8; 32] = hex::decode(s)
        .map_err(|_| LicenceError::BadKey)?
        .try_into()
        .map_err(|_| LicenceError::BadKey)?;
    VerifyingKey::from_bytes(&bytes).map_err(|_| LicenceError::BadKey)
}

pub fn sign_detached(payload: &[u8], signing_key_hex: &str) -> Result<String, LicenceError> {
    let sk = signing_key_from_hex(signing_key_hex)?;
    let sig = sk.sign(payload);
    Ok(format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(payload),
        URL_SAFE_NO_PAD.encode(sig.to_bytes())
    ))
}

pub fn open_signed(blob: &str, verifying_key_hex: &str) -> Result<Vec<u8>, SignedBlobError> {
    let vk = verifying_key_from_hex(verifying_key_hex).map_err(|_| SignedBlobError::Malformed)?;
    let (payload_b64, sig_b64) = blob.split_once('.').ok_or(SignedBlobError::Malformed)?;
    let payload = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| SignedBlobError::Malformed)?;
    let sig_bytes: [u8; 64] = URL_SAFE_NO_PAD
        .decode(sig_b64)
        .map_err(|_| SignedBlobError::Malformed)?
        .try_into()
        .map_err(|_| SignedBlobError::Malformed)?;
    let sig = Signature::from_bytes(&sig_bytes);
    vk.verify(&payload, &sig)
        .map_err(|_| SignedBlobError::BadSignature)?;
    Ok(payload)
}
