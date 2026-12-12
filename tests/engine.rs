mod common;

use common::*;
use keygate::{ActivateRequest, EngineError, LicenceService, Meta, Perms, SignedLicence, Status};

fn verifies(svc: &LicenceService, lic: &SignedLicence, now: u64) -> bool {
    LicenceService::verify(lic, svc.root_public_key(), ID, now, &[]).is_ok()
}

async fn status(svc: &LicenceService) -> Status {
    svc.registration(ID).await.unwrap().unwrap().status
}

#[tokio::test]
async fn register_stores_meta() {
    let svc = service().await;
    register(&svc).await;
    let r = svc.registration(ID).await.unwrap().unwrap();
    assert_eq!(r.meta.get("label").map(String::as_str), Some("DESK-1"));
    assert_eq!(r.status, Status::Trial);
    assert_eq!(r.created_at, NOW);
}

#[tokio::test]
async fn unknown_id_has_no_registration() {
    let svc = service().await;
    assert!(svc.registration("ghost").await.unwrap().is_none());
}

#[tokio::test]
async fn register_then_activate_produces_a_verifiable_licence() {
    let svc = service().await;
    register(&svc).await;
    let lic = activate(&svc, Perms::from_bits(0b11)).await;
    assert!(verifies(&svc, &lic, NOW + 100));
    assert_eq!(status(&svc).await, Status::Active);
}

#[tokio::test]
async fn token_meta_is_signed_into_the_licence() {
    let svc = service().await;
    register(&svc).await;
    let lic = activate(&svc, Perms::ALL).await;
    let v = LicenceService::verify(&lic, svc.root_public_key(), ID, NOW + 1, &[]).unwrap();
    assert_eq!(
        v.claims.meta.get("reseller").map(String::as_str),
        Some("reseller-7")
    );
    assert!(!v.claims.meta.contains_key("customer_ref"));
}

#[tokio::test]
async fn renew_keeps_perms_and_token_meta() {
    let svc = service().await;
    register(&svc).await;
    activate(&svc, Perms::from_bits(0b101)).await;
    let lic = svc.renew(ID, YEAR, NOW + 10, "n2".into()).await.unwrap();
    let v = LicenceService::verify(&lic, svc.root_public_key(), ID, NOW + 20, &[]).unwrap();
    assert_eq!(v.claims.perms.bits(), 0b101);
    assert_eq!(
        v.claims.meta.get("reseller").map(String::as_str),
        Some("reseller-7")
    );
}

#[tokio::test]
async fn activate_unregistered_id_is_not_found() {
    let svc = service().await;
    let err = svc
        .activate(
            ActivateRequest {
                id: "ghost".into(),
                perms: Perms::NONE,
                validity_secs: YEAR,
                nonce: "n".into(),
                token_meta: Meta::new(),
            },
            NOW,
        )
        .await
        .unwrap_err();
    assert_eq!(err, EngineError::NotFound);
}

#[tokio::test]
async fn revoke_sets_inactive_and_stops_refresh() {
    let svc = service().await;
    register(&svc).await;
    activate(&svc, Perms::ALL).await;
    svc.revoke(ID).await.unwrap();
    assert_eq!(status(&svc).await, Status::Inactive);
    let hb = svc.heartbeat(ID, NOW + 100).await.unwrap();
    assert_eq!(hb.status, Status::Inactive);
    assert!(hb.refreshed.is_none());
}

#[tokio::test]
async fn heartbeat_active_refreshes_and_lists_revocations() {
    let svc = service().await;
    register(&svc).await;
    activate(&svc, Perms::from_bits(0b1)).await;
    svc.revoke_intermediate("some-old-kid").await.unwrap();
    svc.revoke_intermediate("some-old-kid").await.unwrap();

    let hb = svc.heartbeat(ID, NOW + 86_400).await.unwrap();
    assert_eq!(hb.status, Status::Active);
    assert_eq!(hb.revoked_kids, vec!["some-old-kid".to_string()]);
    let refreshed = hb
        .refreshed
        .expect("active registration refreshes its lease");
    assert!(verifies(&svc, &refreshed, NOW + 86_400));
}

#[tokio::test]
async fn data_survives_reconnect_with_a_file_database() {
    let path = std::env::temp_dir().join(format!("keygate-test-{}.db", std::process::id()));
    let url = format!("sqlite://{}?mode=rwc", path.display());
    {
        let svc = LicenceService::connect_dev(url.as_str(), PRODUCT)
            .await
            .unwrap();
        register(&svc).await;
    }
    let svc = LicenceService::connect_dev(url.as_str(), PRODUCT)
        .await
        .unwrap();
    assert!(svc.registration(ID).await.unwrap().is_some());
    let _ = std::fs::remove_file(&path);
}
