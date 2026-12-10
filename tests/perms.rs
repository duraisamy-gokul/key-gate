use keygate::Perms;

#[test]
fn insert_remove_and_contains() {
    let mut p = Perms::NONE;
    assert!(!p.contains_bit(1 << 0));
    p.insert_bit(1 << 0);
    p.insert_bit(1 << 1);
    assert!(p.contains_bit(1 << 0));
    assert!(p.contains_bit(1 << 1));
    assert!(!p.contains_bit(1 << 2));
    p.remove_bit(1 << 1);
    assert!(!p.contains_bit(1 << 1));
}

#[test]
fn from_bits_and_union() {
    let a = Perms::from_bits(0b0001);
    let b = Perms::from_bits(0b0100);
    assert_eq!(a.union(b).bits(), 0b0101);
}

#[test]
fn zero_bit_is_never_contained() {
    assert!(!Perms::ALL.contains_bit(0));
}
