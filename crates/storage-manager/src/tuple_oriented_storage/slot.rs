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

#[repr(transparent)]
#[derive(Debug, Copy, Clone, Pod, Zeroable, TransparentWrapper)]
pub struct Slot(u32);

impl Slot {
    pub fn new(offset: u16, size: u16, flags: SlotFlags) -> Self {
        assert!(offset < (1 << 15), "offset must fit in 15 bits");
        assert!(size < (1 << 13), "size must fit in 13 bits");

        let raw = ((offset as u32) << 17) | ((size as u32) << 4) | (flags.bits() as u32);
        Self(raw)
    }

    pub fn offset(&self) -> u16 {
        extract_bit_slice(self.0, 17, 31) as u16
    }

    pub fn size(&self) -> u16 {
        extract_bit_slice(self.0, 4, 17) as u16
    }

    pub fn flags(&self) -> SlotFlags {
        match self.0 & 0b11 {
            0b00 => SlotFlags::Deleted,
            0b01 => SlotFlags::InUse,
            0b10 => SlotFlags::Free,
            _ => unreachable!("invalid flag bits"),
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

