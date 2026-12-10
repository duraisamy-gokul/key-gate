#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint {
    pub(crate) hashes: [Option<String>; 6],
}
