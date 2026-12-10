use sha2::{Digest, Sha256};

use crate::types::Fingerprint;

fn hash_signal(salt: &str, value: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt.as_bytes());
    h.update(b"\x00");
    h.update(value.as_bytes());
    hex::encode(h.finalize())
}

impl Fingerprint {
    pub fn from_raw(salt: &str, raw: [Option<&str>; 6]) -> Self {
        let hashes = raw.map(|v| v.map(|value| hash_signal(salt, value)));
        Fingerprint { hashes }
    }

    pub fn device_id(&self) -> String {
        let mut h = Sha256::new();
        for (i, slot) in self.hashes.iter().enumerate() {
            if let Some(hash) = slot {
                h.update([i as u8]);
                h.update(hash.as_bytes());
            }
        }
        hex::encode(h.finalize())[..16].to_string()
    }

    pub fn matching_signals(&self, other: &Fingerprint) -> usize {
        self.hashes
            .iter()
            .zip(other.hashes.iter())
            .filter(|(a, b)| match (a, b) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            })
            .count()
    }

    pub fn matches(&self, other: &Fingerprint, quorum: usize) -> bool {
        self.matching_signals(other) >= quorum
    }
}
