use crate::types::Perms;

impl Perms {
    pub const NONE: Perms = Perms(0);
    pub const ALL: Perms = Perms(u32::MAX);

    pub fn from_bits(bits: u32) -> Perms {
        Perms(bits)
    }

    pub fn bits(&self) -> u32 {
        self.0
    }

    pub fn insert_bit(&mut self, bit: u32) {
        self.0 |= bit;
    }

    pub fn remove_bit(&mut self, bit: u32) {
        self.0 &= !bit;
    }

    pub fn contains_bit(&self, bit: u32) -> bool {
        self.0 & bit == bit && bit != 0
    }

    pub fn union(self, other: Perms) -> Perms {
        Perms(self.0 | other.0)
    }
}
