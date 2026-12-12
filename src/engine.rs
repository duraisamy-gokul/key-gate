use crate::cert::{sign_cert, CERT_VERSION};
use crate::crypto;
use crate::licence::verify_licence;
use crate::token::{sign, TOKEN_VERSION};
use crate::types::{
    ActivateRequest, Claims, Config, Db, EngineError, HeartbeatResult, IntermediateCert,
    KeyPairHex, LicenceError, LicenceService, Meta, Perms, RegisterRequest, Registration,
    SignedLicence, Status, StoredLicence, VerifiedLicence,
};

const DEFAULT_LEASE_SECS: u64 = 14 * 86_400;

impl LicenceService {
    pub async fn connect(config: Config) -> Result<Self, EngineError> {
        Ok(Self {
            db: Db::connect(&config.database_url).await?,
            product: config.product,
            lease_secs: DEFAULT_LEASE_SECS,
            root_public_key: config.root_public_key,
            intermediate_signing_key: config.intermediate_signing_key,
            intermediate_cert: config.intermediate_cert,
            intermediate_kid: config.intermediate_kid,
        })
    }

    pub async fn connect_dev(
        database_url: impl Into<String>,
        product: impl Into<String>,
    ) -> Result<Self, EngineError> {
        let root = Self::generate_keypair();
        let intermediate = Self::generate_keypair();
        let kid = "dev-intermediate-1".to_string();
        let signed_cert = Self::sign_intermediate(
            &kid,
            &intermediate.verifying_key,
            0,
            u64::MAX / 2,
            &root.signing_key,
        )?;
        Self::connect(Config {
            database_url: database_url.into(),
            product: product.into(),
            root_public_key: root.verifying_key,
            intermediate_signing_key: intermediate.signing_key,
            intermediate_cert: signed_cert,
            intermediate_kid: kid,
        })
        .await
    }

    pub fn generate_keypair() -> KeyPairHex {
        crypto::generate_keypair()
    }

    pub fn sign_intermediate(
        kid: &str,
        intermediate_public_key: &str,
        iat: u64,
        exp: u64,
        root_signing_key: &str,
    ) -> Result<String, LicenceError> {
        let cert = IntermediateCert {
            v: CERT_VERSION,
            kid: kid.to_string(),
            pubkey: intermediate_public_key.to_string(),
            iat,
            exp,
        };
        sign_cert(&cert, root_signing_key)
    }

    pub fn verify(
        licence: &SignedLicence,
        root_public_key: &str,
        expected_id: &str,
        now: u64,
        revoked_kids: &[String],
    ) -> Result<VerifiedLicence, LicenceError> {
        verify_licence(licence, root_public_key, expected_id, now, revoked_kids)
    }

    pub fn with_lease_secs(mut self, lease_secs: u64) -> Self {
        self.lease_secs = lease_secs;
        self
    }

    pub fn product(&self) -> &str {
        &self.product
    }

    pub fn root_public_key(&self) -> &str {
        &self.root_public_key
    }

    pub fn intermediate_cert(&self) -> &str {
        &self.intermediate_cert
    }

    pub fn intermediate_kid(&self) -> &str {
        &self.intermediate_kid
    }

    pub async fn register(
        &self,
        req: RegisterRequest,
        now: u64,
    ) -> Result<Registration, EngineError> {
        let registration = Registration {
            id: req.id,
            status: Status::Trial,
            created_at: now,
            meta: req.meta,
        };
        self.db.upsert_machine(&registration).await?;
        Ok(registration)
    }

    pub async fn registration(&self, id: &str) -> Result<Option<Registration>, EngineError> {
        self.db.get_machine(id).await
    }

    pub async fn activate(
        &self,
        req: ActivateRequest,
        now: u64,
    ) -> Result<SignedLicence, EngineError> {
        self.require_registration(&req.id).await?;
        let licence = self
            .mint(
                &req.id,
                req.perms,
                req.validity_secs,
                now,
                req.nonce,
                req.token_meta,
            )
            .await?;
        self.db.set_status(&req.id, Status::Active).await?;
        Ok(licence)
    }

    pub async fn renew(
        &self,
        id: &str,
        validity_secs: u64,
        now: u64,
        nonce: String,
    ) -> Result<SignedLicence, EngineError> {
        self.require_registration(id).await?;
        let (perms, meta) = self
            .db
            .get_licence(id)
            .await?
            .map(|l| (Perms(l.perms), l.meta))
            .unwrap_or_default();
        let licence = self
            .mint(id, perms, validity_secs, now, nonce, meta)
            .await?;
        self.db.set_status(id, Status::Active).await?;
        Ok(licence)
    }

    pub async fn revoke(&self, id: &str) -> Result<(), EngineError> {
        self.require_registration(id).await?;
        self.db.set_status(id, Status::Inactive).await?;
        self.db.mark_licence_revoked(id).await
    }

    pub async fn revoke_intermediate(&self, kid: &str) -> Result<(), EngineError> {
        self.db.add_revoked_kid(kid).await
    }

    pub async fn heartbeat(&self, id: &str, now: u64) -> Result<HeartbeatResult, EngineError> {
        let registration = self.require_registration(id).await?;
        let refreshed = match (registration.status, self.db.get_licence(id).await?) {
            (Status::Active, Some(l)) if !l.revoked && now < l.expires_at => Some(
                self.mint(
                    id,
                    Perms(l.perms),
                    l.expires_at.saturating_sub(now),
                    now,
                    "heartbeat".to_string(),
                    l.meta,
                )
                .await?,
            ),
            _ => None,
        };
        Ok(HeartbeatResult {
            status: registration.status,
            revoked_kids: self.db.revoked_kids().await?,
            refreshed,
        })
    }

    async fn require_registration(&self, id: &str) -> Result<Registration, EngineError> {
        self.db.get_machine(id).await?.ok_or(EngineError::NotFound)
    }

    async fn mint(
        &self,
        id: &str,
        perms: Perms,
        validity_secs: u64,
        now: u64,
        nonce: String,
        meta: Meta,
    ) -> Result<SignedLicence, EngineError> {
        let exp = now.saturating_add(validity_secs);
        let claims = Claims {
            v: TOKEN_VERSION,
            lic: self.product.clone(),
            sub: id.to_string(),
            perms,
            iat: now,
            exp,
            lease_until: now.saturating_add(self.lease_secs),
            nonce,
            meta: meta.clone(),
        };
        let token = sign(&claims, &self.intermediate_signing_key)?;
        self.db
            .put_licence(&StoredLicence {
                id: id.to_string(),
                token: token.clone(),
                perms: perms.bits(),
                issued_at: now,
                expires_at: exp,
                revoked: false,
                meta,
            })
            .await?;
        Ok(SignedLicence {
            token,
            intermediate_cert: self.intermediate_cert.clone(),
        })
    }
}
