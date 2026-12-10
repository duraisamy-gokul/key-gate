use super::db::Db;

pub struct LicenceService {
    pub(crate) db: Db,
    pub(crate) product: String,
    pub(crate) lease_secs: u64,
    pub(crate) root_public_key: String,
    pub(crate) intermediate_signing_key: String,
    pub(crate) intermediate_cert: String,
    pub(crate) intermediate_kid: String,
}
