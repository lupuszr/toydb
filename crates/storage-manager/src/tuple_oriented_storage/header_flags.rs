use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not};

use bytemuck::{Pod, TransparentWrapper, Zeroable};

/// Represents a set of flags for a tuple header, stored as a `u16`.
///
/// These flags can indicate various properties of a tuple, such as its type (data, index, meta),
/// compression status, dirty state, or locked status.
#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq, Zeroable, Pod, TransparentWrapper)]
pub struct HeaderFlags(u16);

impl BitOr for HeaderFlags {
    type Output = Self;
    /// Performs a bitwise OR operation between two `HeaderFlags`.
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
impl BitAnd for HeaderFlags {
    type Output = Self;
    /// Performs a bitwise AND operation between two `HeaderFlags`.
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}
impl BitOrAssign for HeaderFlags {
    /// Performs a bitwise OR assignment operation on `HeaderFlags`.
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}
impl BitAndAssign for HeaderFlags {
    /// Performs a bitwise AND assignment operation on `HeaderFlags`.
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}
impl Not for HeaderFlags {
    type Output = Self;
    /// Performs a bitwise NOT operation on `HeaderFlags`.
    fn not(self) -> Self {
        Self(!self.0)
    }
}

impl HeaderFlags {
    /// An empty set of flags, representing no specific properties.
    pub const EMPTY: Self = Self(0);
    /// Flag indicating that the tuple contains user data.
    pub const DATA: Self = Self(0b0000_0000_0000_0001);
    /// Flag indicating that the tuple is part of an index.
    pub const INDEX: Self = Self(0b0000_0000_0000_0010);
    /// Flag indicating that the tuple contains metadata.
    pub const META: Self = Self(0b0000_0000_0000_0100);
    /// Flag indicating that the tuple's data is compressed.
    pub const COMPRESSED: Self = Self(0b0000_0000_0000_1000);
    /// Flag indicating that the tuple has been modified and needs to be written back to storage.
    pub const DIRTY: Self = Self(0b0000_0000_0001_0000);
    /// Flag indicating that the tuple is currently locked for exclusive access.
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
        if self.contains(Self::DATA) {
            parts.push("DATA");
        }
        if self.contains(Self::INDEX) {
            parts.push("INDEX");
        }
        if self.contains(Self::META) {
            parts.push("META");
        }
        if self.contains(Self::COMPRESSED) {
            parts.push("COMPRESSED");
        }
        if self.contains(Self::DIRTY) {
            parts.push("DIRTY");
        }
        if self.contains(Self::LOCKED) {
            parts.push("LOCKED");
        }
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
