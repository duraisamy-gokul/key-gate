use keygate::Fingerprint;

const SALT: &str = "test-salt";
const QUORUM: usize = 4;

fn full(raw: [&str; 6]) -> Fingerprint {
    Fingerprint::from_raw(SALT, raw.map(Some))
}

#[test]
fn device_id_is_stable_and_short() {
    let fp = full(["g", "u", "b", "d", "c", "m"]);
    let id = fp.device_id();
    assert_eq!(id.len(), 16);
    assert_eq!(id, full(["g", "u", "b", "d", "c", "m"]).device_id());
}

#[test]
fn salt_changes_the_device_id() {
    let raw = ["g", "u", "b", "d", "c", "m"].map(Some);
    assert_ne!(
        Fingerprint::from_raw("salt-a", raw).device_id(),
        Fingerprint::from_raw("salt-b", raw).device_id()
    );
}

#[test]
fn same_hardware_matches() {
    let a = full(["g", "u", "b", "d", "c", "m"]);
    let b = full(["g", "u", "b", "d", "c", "m"]);
    assert_eq!(a.matching_signals(&b), 6);
    assert!(a.matches(&b, QUORUM));
}

#[test]
fn swapped_disk_and_nic_still_matches() {
    let a = full(["g", "u", "b", "disk1", "c", "mac1"]);
    let b = full(["g", "u", "b", "disk2", "c", "mac2"]);
    assert_eq!(a.matching_signals(&b), 4);
    assert!(a.matches(&b, QUORUM));
}

#[test]
fn different_hardware_fails_quorum() {
    let a = full(["g1", "u1", "b1", "d1", "c1", "m1"]);
    let b = full(["g2", "u2", "b2", "d2", "c2", "m2"]);
    assert_eq!(a.matching_signals(&b), 0);
    assert!(!a.matches(&b, QUORUM));
    assert_ne!(a.device_id(), b.device_id());
}

#[test]
fn missing_signals_do_not_match() {
    let a = Fingerprint::from_raw(SALT, [Some("g"), None, None, None, None, None]);
    let b = Fingerprint::from_raw(SALT, [Some("g"), None, None, None, None, None]);
    assert_eq!(a.matching_signals(&b), 1);
    assert!(!a.matches(&b, QUORUM));
}
