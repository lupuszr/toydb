// +-----------------------------+
// | TupleHeader                 |
// +-----------------------------+
// | NullBitmap?                 |
// +-----------------------------+
// | OffsetTable?                |
// +-----------------------------+
// | Payload bytes...            |
// +-----------------------------+

use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not};

use bytemuck::{Pod, TransparentWrapper, Zeroable};

#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq, Zeroable, Pod, TransparentWrapper)]
pub struct TupleFlags(u16);

impl BitOr for TupleFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
impl BitAnd for TupleFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}
impl BitOrAssign for TupleFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}
impl BitAndAssign for TupleFlags {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}
impl Not for TupleFlags {
    type Output = Self;
    fn not(self) -> Self {
        Self(!self.0)
    }
}

/// TupleFlags
/// size: 2 bytes
/// it contains:
/// - has nulls
/// - has offset table
///
///
impl TupleFlags {
    pub const HAS_NULLS: Self = Self(0b0000_0000_0000_0001);
    pub const HAS_OFFSET_TABLE: Self = Self(0b0000_0000_0000_0010);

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
    pub const fn has_nulls(&self) -> bool {
        self.contains(Self::HAS_NULLS)
    }

    #[inline(always)]
    pub const fn has_offset_table(&self) -> bool {
        self.contains(Self::HAS_OFFSET_TABLE)
    }
}

/// TupleHeader
/// size: 8 bytes
/// it contains:
/// - payload start offset
/// - number of attributes
/// - flags
///
/// If you only know the slot’s (offset, size), you can locate the tuple in the page, but without nattrs you can’t know:
///   - How many bits the null bitmap should have.
///   - How many u16s to read in the offset table.
///   - Where exactly the payload starts (hoff) is still calculable from flags, but you need nattrs to compute nullmap length and offset table length.
///
#[repr(C, align(8))]
#[derive(Copy, Clone, PartialEq, Eq, Zeroable, Pod)]
pub struct TupleHeader {
    payload_start: u16,
    number_of_attributes: u16,
    flags: TupleFlags,
    _padding: u16,
}

pub struct TupleNullBitmap([u8]);

/// Tuple start address (aligned to 8)
/// │
/// ├── [ TupleHeader (16B) ]
/// │      payload_start    → offset to payload
/// │      number_of_attributes  → # of attributes
/// │      flags   → HAS_NULLS, etc.
/// │      _padding    → alignment/future use
/// │
/// ├── [ Null Bitmap ((nattrs+7)/8 bytes) ]  only if HAS_NULLS
/// │      bit 0  → col0 null?
/// │      bit 1  → col1 null?
/// │      ...
/// │
/// ├── [ Padding (0..7 bytes) ]              align payload start to 8
/// │
/// └── [ Payload (attribute bytes) ]
///        col0 bytes
///        col1 bytes
///        ...
///        colN bytes
#[repr(C, align(8))]
pub struct TupleBytes([u8]);

impl TupleBytes {
    #[inline]
    pub fn from_slice(s: &[u8]) -> &Self {
        // same layout as [u8], just a newtype view
        unsafe { &*(s as *const [u8] as *const Self) }
    }
    #[inline]
    pub fn from_slice_mut(s: &mut [u8]) -> &mut Self {
        unsafe { &mut *(s as *mut [u8] as *mut Self) }
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    #[inline]
    pub fn as_mut_bytes(&mut self) -> &mut [u8] {
        &mut self.0
    }

    #[inline]
    pub fn size(&self) -> usize {
        self.0.len()
    }

    // fn construct_null_bitmap<'a>(&self, number_of_attributes: u16) -> &'a [u8] {
    //     let null_bitmap_size = (number_of_attributes + 7) / 8;
    //     let null_bitmap = [0; null_bitmap_size];
    //     &self.0.copy_from_slice();
    // }

    // #[inline]
    // pub fn new(payload_start: u16, number_of_attributes: u16, flags: TupleFlags) -> Self {
}
