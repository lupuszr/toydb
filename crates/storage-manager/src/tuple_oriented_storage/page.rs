use bytemuck::{Pod, TransparentWrapper, Zeroable, bytes_of};
use std::{collections::HashMap, mem};

use crate::tuple_oriented_storage::{
    header_flags::HeaderFlags,
    page_header::PageHeader,
    slot::{Slot, SlotFlags},
    tuple::TupleBytes,
};

// +-----------------------------+
// | Page Header (128B)      |
// +-----------------------------+
// | Line Pointer Array (slots) |
// +-----------------------------+
// | Free Space                 |
// | ...                        |
// +-----------------------------+
// | Tuple Data (bottom-up)     |
// +-----------------------------+

#[derive(thiserror::Error, Debug, PartialEq, Eq)]
pub enum StorageManagerError {
    #[error("page is full")]
    PageFull,

    #[error("slot is not aligned")]
    SlotNotAligned,

    #[error("no place for slot")]
    NoPlaceForSlot,

    #[error("slot overflow")]
    SlotOverflow,

    #[error("slot not found")]
    SlotNotFound,
}

pub struct StorageManager {}

pub struct PageId(pub u32);

pub trait PageMetadata {
    fn get_page_id(&self) -> PageId;
    fn set_page_id(&mut self, page_id: PageId);
}

pub struct PageSchema {}

pub struct EncodingMeta {}

// 8KB
pub const PAGE_SIZE: usize = 8 * 1024;
const SLOT_SIZE: usize = size_of::<Slot>();
const HEADER_SIZE: usize = size_of::<PageHeader>();

#[repr(C, align(8))] // align page to 8 so buf starts 8-byte aligned
pub struct Page<const SIZE: usize = PAGE_SIZE> {
    pub buf: [u8; SIZE],
    pub page_id: PageId,
}

impl<const SIZE: usize> Page<SIZE> {
    pub fn new_data_page(log_sequence_number: u64, page_id: PageId) -> Self {
        let lower = HEADER_SIZE as u16;
        let mut page = Self {
            buf: [0; SIZE],
            page_id,
        };

        let header_mut = page.header_mut();
        *header_mut = PageHeader::new(
            log_sequence_number,
            HeaderFlags::new(HeaderFlags::DATA),
            lower,
            SIZE as u16,
        );

        page
    }

    #[inline]
    pub fn header_mut(&mut self) -> &mut PageHeader {
        bytemuck::from_bytes_mut(&mut self.buf[..HEADER_SIZE])
    }

    #[inline]
    pub fn last_slot_mut(&mut self) -> Option<&mut Slot> {
        let lower = self.header().lower;
        let slot_start = lower as usize - SLOT_SIZE;
        if slot_start <= HEADER_SIZE {
            return None;
        }
        // the size of the slot is 4 bytes
        let slot_range = slot_start..lower as usize;
        debug_assert_eq!(
            (&self.buf[slot_start] as *const u8 as usize) % align_of::<Slot>(),
            0,
            "slot not properly aligned"
        );
        let res = bytemuck::from_bytes_mut::<Slot>(&mut self.buf[slot_range]);
        Some(res)
    }

    #[inline]
    pub fn header(&self) -> &PageHeader {
        bytemuck::from_bytes(&self.buf[..HEADER_SIZE])
    }

    #[inline]
    pub fn is_data(&self) -> bool {
        self.header().header_flags.is_data()
    }

    #[inline]
    pub fn is_index(&self) -> bool {
        self.header().header_flags.is_index()
    }

    #[inline]
    pub fn is_dirty(&self) -> bool {
        self.header().header_flags.is_dirty()
    }

    #[inline]
    pub fn set_dirty(&mut self) {
        self.header_mut().header_flags.set_dirty();
    }

    /// Appends a new slot to the page.
    ///
    /// This method adds the given `slot` to the page, typically at the next available position.
    /// It updates the page's internal state to reflect the new slot.
    ///
    /// # Arguments
    ///
    /// * `slot` - The `Slot` to be appended to the page.
    ///
    /// # Returns
    ///
    /// A `Result` which is:
    /// * `Ok(u16)` - The offset within the page where the slot was successfully appended.
    /// * `Err(StorageManagerError)` - An error if the slot could not be appended (e.g., page is full).
    #[inline]
    pub fn append_slot(&mut self, slot: Slot) -> Result<u16, StorageManagerError> {
        // extract slot_start and upper from page header
        let (slot_start, upper) = {
            let lower = self.header().lower;
            let upper = self.header().upper;
            (lower as usize, upper)
        };

        // check if there is place for slot
        if slot_start + SLOT_SIZE > upper as usize {
            return Err(StorageManagerError::NoPlaceForSlot);
        }

        // update page header with new slot_start
        {
            let header = self.header_mut();
            if header.lower as usize + SLOT_SIZE > upper as usize {
                return Err(StorageManagerError::SlotOverflow);
            }
            header.lower += SLOT_SIZE as u16;
        }

        // calculate slot index
        let slot_index = (slot_start - HEADER_SIZE as usize) / SLOT_SIZE;

        // copy slot to page buffer
        let slot_range = slot_start..slot_start + SLOT_SIZE;
        self.buf[slot_range].copy_from_slice(bytes_of(&slot));

        // return slot index
        Ok(slot_index as u16)
    }

    /// Retrieves a slot from the page at the given index.
    ///
    /// # Arguments
    ///
    /// * `slot_index` - The 0-based index of the slot to retrieve.
    ///
    /// # Returns
    ///
    /// A `Result` which is:
    /// - `Ok(Slot)` containing the requested slot if successful.
    /// - `Err(StorageManagerError)` if the `slot_index` is out of bounds or another error occurs.
    #[inline]
    pub fn get_slot(&self, slot_index: u16) -> Result<Slot, StorageManagerError> {
        let last_slot_end = self.header().lower as usize;
        let slot_address_start = HEADER_SIZE as usize;
        let target_slot_address = slot_address_start + slot_index as usize * SLOT_SIZE;

        if target_slot_address >= last_slot_end {
            return Err(StorageManagerError::SlotNotFound);
        }

        let slot_range = target_slot_address..target_slot_address + SLOT_SIZE;
        let slot: Slot = *bytemuck::from_bytes(&self.buf[slot_range]);
        Ok(slot)
    }

    pub fn get_slot_mut(&mut self, slot_index: u16) -> Result<&mut Slot, StorageManagerError> {
        let last_slot_end = self.header().lower as usize;
        let slot_address_start = HEADER_SIZE as usize;
        let target_slot_address = slot_address_start + slot_index as usize * SLOT_SIZE;

        if target_slot_address >= last_slot_end {
            return Err(StorageManagerError::SlotNotFound);
        }

        let slot_range = target_slot_address..target_slot_address + SLOT_SIZE;
        let slot = bytemuck::from_bytes_mut::<Slot>(&mut self.buf[slot_range]);
        Ok(slot)
    }

    pub fn append_tuple(&mut self, tuple: &TupleBytes) -> Result<u16, StorageManagerError> {
        let (lower, upper) = {
            let lower = self.header().lower;
            let upper = self.header().upper;
            (lower as usize, upper as usize)
        };

        // check if there is place for tuple
        let tuple_size = tuple.size();
        if (upper - lower) - SLOT_SIZE < tuple_size {
            return Err(StorageManagerError::PageFull);
        }

        // Add new slot
        let starting_offset = upper - tuple_size;
        let slot = Slot::new(starting_offset as u16, tuple_size as u16, SlotFlags::InUse);
        let slot_index = self.append_slot(slot)?;

        // update buffer
        let tuple_range = (upper - tuple_size)..upper;
        self.buf[tuple_range].copy_from_slice(&tuple.as_bytes());

        {
            let header = self.header_mut();
            header.upper -= tuple_size as u16;
        }

        Ok(slot_index)
    }
}

// tests

mod tests {
    use crate::tuple_oriented_storage::slot::SlotFlags;

    use super::*;

    #[test]
    fn test_page_new_data_page() {
        const PAGE_SIZE: usize = 8 * 1024;
        let page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
        assert_eq!(page.is_data(), true);
        assert_eq!(page.is_dirty(), false);
        assert_eq!(page.is_index(), false);
    }

    #[test]
    fn test_page_append_slot() {
        const PAGE_SIZE: usize = 8 * 1024;
        let mut page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
        let slot = Slot::new(0, 0, SlotFlags::Free);
        let slot_index = page.append_slot(slot).unwrap();
        assert_eq!(slot_index, 0);
    }

    #[test]
    fn test_page_append_100_slots() {
        const PAGE_SIZE: usize = 8 * 1024;
        let mut page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
        for i in 0..100 {
            let slot = Slot::new(i, 0, SlotFlags::Free);
            page.append_slot(slot).unwrap();
        }
        assert_eq!(
            page.header().lower,
            HEADER_SIZE as u16 + 100 * SLOT_SIZE as u16
        );
    }

    #[test]
    fn test_page_get_slot() {
        const PAGE_SIZE: usize = 8 * 1024;
        let mut page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
        let slot = Slot::new(0, 0, SlotFlags::Free);
        page.append_slot(slot).unwrap();
        let slot = page.get_slot(0).unwrap();
        assert_eq!(slot, slot);
    }

    #[test]
    fn test_page_get_slot_not_found() {
        const PAGE_SIZE: usize = 8 * 1024;
        let page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
        let slot = page.get_slot(0).unwrap_err();
        assert_eq!(slot, StorageManagerError::SlotNotFound);
    }

    #[test]
    fn test_page_append_tuple() {
        const PAGE_SIZE: usize = 8 * 1024;
        let mut page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));

        // Create a simple tuple with some test data
        let test_data = b"hello world";
        let tuple = TupleBytes::from_slice(test_data);

        let slot_index = page.append_tuple(&tuple).unwrap();
        let slot = page.get_slot(slot_index).unwrap();
        // Verify the tuple was placed correctly
        assert_eq!(slot.offset(), PAGE_SIZE as u16 - test_data.len() as u16);
        let tuple_offset = slot.offset();
        // Verify header was updated
        assert_eq!(
            page.header().upper,
            PAGE_SIZE as u16 - test_data.len() as u16
        );
        assert_eq!(page.header().lower, HEADER_SIZE as u16 + SLOT_SIZE as u16);

        // Verify slot was created correctly
        assert_eq!(slot.size(), test_data.len() as u16);
        assert_eq!(slot.flags(), SlotFlags::InUse);

        // Verify tuple data was stored correctly
        let stored_data =
            &page.buf[tuple_offset as usize..(tuple_offset as usize + test_data.len())];
        assert_eq!(stored_data, test_data);
    }

    #[test]
    fn test_page_append_multiple_tuples() {
        const PAGE_SIZE: usize = 8 * 1024;
        let mut page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));

        let data1 = b"first";
        let data2 = b"second";

        let tuple1 = TupleBytes::from_slice(data1);
        let tuple2 = TupleBytes::from_slice(data2);

        let slot_index_1 = page.append_tuple(&tuple1).unwrap();
        let slot_index_2 = page.append_tuple(&tuple2).unwrap();

        // Second tuple should be placed before first tuple (bottom-up)
        assert!(slot_index_1 < slot_index_2);

        // Verify both tuples are accessible
        let slot1 = page.get_slot(0).unwrap();
        let slot2 = page.get_slot(1).unwrap();

        let offset1 = PAGE_SIZE - data1.len();
        let offset2 = offset1 - data2.len();

        assert_eq!(slot1.offset() as usize, offset1);
        assert_eq!(slot2.offset() as usize, offset2);
    }
}
