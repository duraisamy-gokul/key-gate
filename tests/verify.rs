mod common;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use common::*;
use keygate::{LicenceError, LicenceService, Perms, SignedLicence};

#[tokio::test]
async fn full_chain_verifies_against_root_only() {
    let svc = service_with_cert(NOW, NOW + 10 * YEAR).await;
    let lic = issued(&svc).await;
    let v = LicenceService::verify(&lic, svc.root_public_key(), ID, NOW + 100, &[]).unwrap();
    assert_eq!(v.claims.sub, ID);
    assert_eq!(v.claims.lic, PRODUCT);
    assert!(v.claims.perms.contains_bit(1 << 0));
    assert!(!v.claims.perms.contains_bit(1 << 4));
    assert_eq!(v.cert.kid, KID);
}

#[tokio::test]
async fn wrong_root_key_is_rejected() {
    let svc = service().await;
    let lic = issued(&svc).await;
    let other_root = LicenceService::generate_keypair();
    assert_eq!(
        LicenceService::verify(&lic, &other_root.verifying_key, ID, NOW + 1, &[]),
        Err(LicenceError::BadCertSignature)
    );
}

#[tokio::test]
async fn licence_from_another_issuer_is_rejected() {
    let ours = service().await;
    let theirs = service().await;
    let forged = issued(&theirs).await;
    assert_eq!(
        LicenceService::verify(&forged, ours.root_public_key(), ID, NOW + 1, &[]),
        Err(LicenceError::BadCertSignature)
    );
}

#[tokio::test]
async fn intermediate_cert_from_one_issuer_with_token_from_another_is_rejected() {
    let ours = service().await;
    let theirs = service().await;
    let genuine = issued(&ours).await;
    let foreign = issued(&theirs).await;
    let mixed = SignedLicence {
        token: foreign.token,
        intermediate_cert: genuine.intermediate_cert,
    };
    assert_eq!(
        LicenceService::verify(&mixed, ours.root_public_key(), ID, NOW + 1, &[]),
        Err(LicenceError::BadSignature)
    );
}

#[tokio::test]
async fn tampered_payload_is_rejected() {
    let svc = service().await;
    let lic = issued(&svc).await;
    let (payload_b64, sig_b64) = lic.token.split_once('.').unwrap();
    let mut claims: serde_json::Value =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload_b64).unwrap()).unwrap();
    claims["perms"] = serde_json::json!(Perms::ALL.bits());
    let forged_payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&claims).unwrap());
    let forged = SignedLicence {
        token: format!("{forged_payload}.{sig_b64}"),
        intermediate_cert: lic.intermediate_cert,
    };
    assert_eq!(
        LicenceService::verify(&forged, svc.root_public_key(), ID, NOW + 1, &[]),
        Err(LicenceError::BadSignature)
    );
}

#[tokio::test]
async fn licence_for_another_id_is_rejected() {
    let svc = service().await;
    let lic = issued(&svc).await;
    assert_eq!(
        LicenceService::verify(&lic, svc.root_public_key(), "other-id", NOW + 1, &[]),
        Err(LicenceError::WrongSubject)
    );
}

#[tokio::test]
async fn expired_token_is_rejected() {
    let svc = service().await;
    register(&svc).await;
    let lic = activate_for(&svc, Perms::ALL, 100).await;
    assert_eq!(
        LicenceService::verify(&lic, svc.root_public_key(), ID, NOW + 200, &[]),
        Err(LicenceError::Expired)
    );
}

#[tokio::test]
async fn expired_intermediate_cert_is_rejected() {
    let svc = service_with_cert(NOW, NOW + 50).await;
    let lic = issued(&svc).await;
    assert_eq!(
        LicenceService::verify(&lic, svc.root_public_key(), ID, NOW + 100, &[]),
        Err(LicenceError::CertExpired)
    );
}

#[tokio::test]
async fn revoked_intermediate_is_rejected() {
    let svc = service_with_cert(NOW, NOW + YEAR).await;
    let lic = issued(&svc).await;
    assert_eq!(
        LicenceService::verify(&lic, svc.root_public_key(), ID, NOW + 1, &[KID.to_string()]),
        Err(LicenceError::CertRevoked)
    );
}

#[tokio::test]
async fn garbage_token_is_malformed() {
    let svc = service().await;
    let lic = issued(&svc).await;
    let garbage = SignedLicence {
        token: "not-a-token".into(),
        intermediate_cert: lic.intermediate_cert,
    };
    assert_eq!(
        LicenceService::verify(&garbage, svc.root_public_key(), ID, NOW + 1, &[]),
        Err(LicenceError::Malformed)
    );
}

#[tokio::test]
async fn invalid_root_key_is_malformed() {
    let svc = service().await;
    let lic = issued(&svc).await;
    assert_eq!(
        LicenceService::verify(&lic, "not-hex", ID, NOW + 1, &[]),
        Err(LicenceError::Malformed)
    );
}
