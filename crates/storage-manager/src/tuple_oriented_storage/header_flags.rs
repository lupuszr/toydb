use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not};

use bytemuck::{Pod, TransparentWrapper, Zeroable};

#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq, Zeroable, Pod, TransparentWrapper)]
pub struct HeaderFlags(u16);


impl BitOr for HeaderFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl BitAnd for HeaderFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl BitOrAssign for HeaderFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl BitAndAssign for HeaderFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl Not for HeaderFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }


impl HeaderFlags {
    pub const EMPTY: Self = Self(0);
    pub const DATA: Self = Self(0b0000_0000_0000_0001);
    pub const INDEX: Self = Self(0b0000_0000_0000_0010);
    pub const META: Self = Self(0b0000_0000_0000_0100);
    pub const COMPRESSED: Self = Self(0b0000_0000_0000_1000);
    pub const DIRTY: Self = Self(0b0000_0000_0001_0000);
    pub const LOCKED: Self = Self(0b0000_0000_0010_0000);

    pub fn new(flags: Self) -> Self {
        flags
    }

    #[inline(always)]
    pub const fn set(self, mask: Self) -> Self {
        Self(self.0 | mask.0)
    }

    #[inline(always)]
    pub const fn clear(self, mask: Self) -> Self {
        Self(self.0 & !mask.0)
    }

    #[inline(always)]
    pub const fn contains(self, mask: Self) -> bool {
        self.0 & mask.0 != 0
    }

    #[inline(always)]
    pub const fn is_dirty(&self) -> bool {
        self.contains(HeaderFlags::DIRTY)
    }

    #[inline(always)]
    pub fn set_dirty(&mut self) {
        self.set(HeaderFlags::DIRTY);
    }

    pub const fn is_data(&self) -> bool {
        self.contains(HeaderFlags::DATA)
    }

    pub const fn is_index(&self) -> bool {
        self.contains(HeaderFlags::INDEX)
    }
}

impl core::fmt::Debug for HeaderFlags {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut parts = vec![];
        if self.contains(Self::DATA)       { parts.push("DATA"); }
        if self.contains(Self::INDEX)      { parts.push("INDEX"); }
        if self.contains(Self::META)       { parts.push("META"); }
        if self.contains(Self::COMPRESSED) { parts.push("COMPRESSED"); }
        if self.contains(Self::DIRTY)      { parts.push("DIRTY"); }
        if self.contains(Self::LOCKED)     { parts.push("LOCKED"); }
        write!(f, "HeaderFlags({})", parts.join(" | "))
    }
}

// tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_flags_debug() {
        let flags = HeaderFlags::new(HeaderFlags::DATA | HeaderFlags::COMPRESSED);
        assert_eq!(format!("{:?}", flags), "HeaderFlags(DATA | COMPRESSED)");
    }

    #[test]
    fn test_header_flags_set() {
        let flags = HeaderFlags::new(HeaderFlags::DATA);
        let flags = flags.set(HeaderFlags::INDEX);
        assert_eq!(format!("{:?}", flags), "HeaderFlags(DATA | INDEX)");
    }

    #[test]
    fn test_header_flags_clear() {
        let flags = HeaderFlags::new(HeaderFlags::DATA | HeaderFlags::INDEX);
        let flags = flags.clear(HeaderFlags::INDEX);
        assert_eq!(format!("{:?}", flags), "HeaderFlags(DATA)");
    }

}