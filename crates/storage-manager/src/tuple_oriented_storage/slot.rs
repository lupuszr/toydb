use bytemuck::{Pod, TransparentWrapper, Zeroable};

fn extract_bit_slice(n: u32, start: u32, end: u32) -> u32 {
    let mask = ((1 << (end - start + 1)) - 1) << start;
    let res = n & mask;
    res >> start
}

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SlotFlags {
    Deleted = 0,
    InUse = 1,
    Free = 2,
}

impl SlotFlags {
    pub fn bits(self) -> u32 {
        match self {
            SlotFlags::Deleted => 0,
            SlotFlags::InUse => 1,
            SlotFlags::Free => 2,
        }
    }
}

/// Represents a slot in a page, encoding the offset, size, and flags of a tuple.
///
/// A `Slot` is a compact `u32` value where different parts of the integer
/// store specific information:
/// - Bits 17-31: Offset (15 bits)
/// - Bits 4-16: Size (13 bits)
/// - Bits 0-3: Flags (4 bits, though only 2 are currently used by `SlotFlags`)
///
/// This structure allows for efficient storage and retrieval of tuple metadata
/// within a page.
#[repr(transparent)]
#[derive(Debug, Copy, Clone, Pod, Zeroable, TransparentWrapper, PartialEq, Eq)]
pub struct Slot(u32);

impl Slot {
    /// Creates a new `Slot` from the given offset, size, and flags.
    ///
    /// The offset, size, and flags are packed into a single `u32` value.
    ///
    /// # Arguments
    /// * `offset` - The starting offset of the tuple within the page.
    ///              Must fit within 15 bits (0 to 32767).
    /// * `size` - The size of the tuple.
    ///            Must fit within 13 bits (0 to 8191).
    /// * `flags` - The status flags for the slot (e.g., `InUse`, `Deleted`, `Free`).
    ///
    /// # Panics
    /// Panics if `offset` or `size` exceed their allocated bit limits.
    pub fn new(offset: u16, size: u16, flags: SlotFlags) -> Self {
        assert!(offset < (1 << 15), "offset must fit in 15 bits");
        assert!(size < (1 << 13), "size must fit in 13 bits");

        // Bit packing:
        // Offset: bits 17-31 (15 bits)
        // Size:   bits 4-16 (13 bits)
        // Flags:  bits 0-3 (4 bits, SlotFlags uses 2)
        let raw = ((offset as u32) << 17) | ((size as u32) << 4) | (flags.bits() as u32);
        Self(raw)
    }

    /// Returns the offset of the tuple within the page.
    ///
    /// This extracts the 15-bit offset value from bits 17-31 of the internal `u32`.
    pub fn offset(&self) -> u16 {
        // Assuming `extract_bit_slice` extracts bits from `start` (inclusive) to `end` (inclusive)
        // and shifts them to the right.
        extract_bit_slice(self.0, 17, 31) as u16
    }

    /// Returns the size of the tuple.
    ///
    /// This extracts the 13-bit size value from bits 4-16 of the internal `u32`.
    pub fn size(&self) -> u16 {
        // Assuming `extract_bit_slice` extracts bits from `start` (inclusive) to `end` (inclusive)
        // and shifts them to the right.
        extract_bit_slice(self.0, 4, 16) as u16
    }

    /// Returns the `SlotFlags` indicating the status of the slot.
    ///
    /// This extracts the 2-bit flag value from bits 0-1 of the internal `u32`
    /// and maps it to the corresponding `SlotFlags` enum variant.
    pub fn flags(&self) -> SlotFlags {
        match self.0 & 0b11 {
            // Mask to get the last 2 bits
            0b00 => SlotFlags::Deleted,
            0b01 => SlotFlags::InUse,
            0b10 => SlotFlags::Free,
            _ => unreachable!("invalid flag bits"), // Should not happen with 2-bit flags
        }
    }
}
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_slot() {
        let slot = Slot::new(10, 100, SlotFlags::InUse);
        assert_eq!(slot.offset(), 10);
        assert_eq!(slot.size(), 100);

        assert_eq!(slot.flags(), SlotFlags::InUse);
    }

    #[test]
    #[should_panic(expected = "offset must fit in 15 bits")]
    fn test_slot_overflow() {
        Slot::new(65535, 1000, SlotFlags::InUse);
    }

    #[test]
    #[should_panic(expected = "size must fit in 13 bits")]
    fn test_slot_overflow_size() {
        Slot::new(10, 8192, SlotFlags::InUse);
    }

    #[test]
    fn test_slot_serialize() {
        let slot = Slot::new(0b111111111111111, 0b01100000, SlotFlags::InUse);
        let serialized = bytemuck::bytes_of(&slot);
        let serialized_internal = bytemuck::bytes_of(&slot.0);

        println!("{:032b}", slot.0);

        assert_eq!(serialized, [0x01, 0x06, 0xFE, 0xFF]);
        assert_eq!(serialized_internal, [0x01, 0x06, 0xFE, 0xFF]);
        assert_eq!(serialized, serialized_internal);
    }
}
