#![allow(dead_code)]

use keygate::{
    ActivateRequest, Config, LicenceService, Meta, Perms, RegisterRequest, SignedLicence,
};

pub const PRODUCT: &str = "DEMO-APP";
pub const ID: &str = "202c4dd20e444045";
pub const YEAR: u64 = 31_536_000;
pub const NOW: u64 = 1_765_000_000;
pub const KID: &str = "int-test";

pub fn meta(pairs: &[(&str, &str)]) -> Meta {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

pub async fn service() -> LicenceService {
    LicenceService::connect_dev("sqlite::memory:", PRODUCT)
        .await
        .unwrap()
}

pub async fn service_with_cert(iat: u64, exp: u64) -> LicenceService {
    let root = LicenceService::generate_keypair();
    let intermediate = LicenceService::generate_keypair();
    let cert = LicenceService::sign_intermediate(
        KID,
        &intermediate.verifying_key,
        iat,
        exp,
        &root.signing_key,
    )
    .unwrap();
    LicenceService::connect(Config {
        database_url: "sqlite::memory:".into(),
        product: PRODUCT.into(),
        root_public_key: root.verifying_key,
        intermediate_signing_key: intermediate.signing_key,
        intermediate_cert: cert,
        intermediate_kid: KID.into(),
    })
    .await
    .unwrap()
}

pub async fn register(svc: &LicenceService) {
    svc.register(
        RegisterRequest {
            id: ID.into(),
            meta: meta(&[("label", "DESK-1"), ("customer_ref", "c-1")]),
        },
        NOW,
    )
    .await
    .unwrap();
}

pub async fn activate_for(svc: &LicenceService, perms: Perms, validity_secs: u64) -> SignedLicence {
    svc.activate(
        ActivateRequest {
            id: ID.into(),
            perms,
            validity_secs,
            nonce: "n1".into(),
            token_meta: meta(&[("reseller", "reseller-7")]),
        },
        NOW,
    )
    .await
    .unwrap()
}

pub async fn activate(svc: &LicenceService, perms: Perms) -> SignedLicence {
    activate_for(svc, perms, YEAR).await
}

pub async fn issued(svc: &LicenceService) -> SignedLicence {
    register(svc).await;
    activate(svc, Perms::from_bits(0b11)).await
}
