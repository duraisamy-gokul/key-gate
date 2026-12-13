use std::time::{SystemTime, UNIX_EPOCH};

use crate::types::{LicenceError, LicenceService};

pub struct ProductionKeys {
    pub root_private_key: String,
    pub root_public_key: String,
    pub intermediate_signing_key: String,
    pub intermediate_cert: String,
    pub intermediate_kid: String,
}

pub fn generate(kid: &str, validity_secs: u64) -> Result<ProductionKeys, LicenceError> {
    let root = LicenceService::generate_keypair();
    let intermediate = LicenceService::generate_keypair();
    let iat = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let exp = iat.saturating_add(validity_secs);
    let intermediate_cert = LicenceService::sign_intermediate(
        kid,
        &intermediate.verifying_key,
        iat,
        exp,
        &root.signing_key,
    )?;
    Ok(ProductionKeys {
        root_private_key: root.signing_key,
        root_public_key: root.verifying_key,
        intermediate_signing_key: intermediate.signing_key,
        intermediate_cert,
        intermediate_kid: kid.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ActivateRequest, Config, Meta, Perms, RegisterRequest};

    #[tokio::test]
    async fn generated_keys_sign_and_verify_a_real_licence() {
        let keys = generate("prod-int-1", 10 * 31_536_000).unwrap();

        let svc = LicenceService::connect(Config {
            database_url: "sqlite::memory:".into(),
            product: "KEYGEN-TEST".into(),
            root_public_key: keys.root_public_key.clone(),
            intermediate_signing_key: keys.intermediate_signing_key.clone(),
            intermediate_cert: keys.intermediate_cert.clone(),
            intermediate_kid: keys.intermediate_kid.clone(),
        })
        .await
        .unwrap();

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        svc.register(
            RegisterRequest {
                id: "device-1".into(),
                meta: Meta::new(),
            },
            now,
        )
        .await
        .unwrap();

        let licence = svc
            .activate(
                ActivateRequest {
                    id: "device-1".into(),
                    perms: Perms::from_bits(0b1),
                    validity_secs: 31_536_000,
                    nonce: "n1".into(),
                    token_meta: Meta::new(),
                },
                now,
            )
            .await
            .unwrap();

        let verified =
            LicenceService::verify(&licence, &keys.root_public_key, "device-1", now + 100, &[])
                .unwrap();
        assert_eq!(verified.claims.sub, "device-1");
        assert_eq!(verified.cert.kid, "prod-int-1");

        let other_root = LicenceService::generate_keypair();
        assert!(LicenceService::verify(
            &licence,
            &other_root.verifying_key,
            "device-1",
            now + 100,
            &[]
        )
        .is_err());
    }
}
