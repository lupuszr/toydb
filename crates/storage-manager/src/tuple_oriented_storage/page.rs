use std::{collections::HashMap, mem};
use bytemuck::{Pod, TransparentWrapper, Zeroable};

use crate::tuple_oriented_storage::{header_flags::HeaderFlags, page_header::PageHeader, slot::Slot};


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

#[derive(thiserror::Error, Debug)]
enum StorageManagerError {}

pub struct StorageManager {}

pub struct PageId(u32);

pub trait PageMetadata {
    fn get_page_id(&self) -> PageId;
    fn set_page_id(&mut self, page_id: PageId);
}

pub struct PageSchema {}

pub struct EncodingMeta {}



pub enum Tuple {
    HeapTuple {
        data: Vec<u8>,
    },
}


// 8KB
const PAGE_SIZE: usize = 8 * 1024;


pub struct Page<const size: usize = PAGE_SIZE> {
    pub buf: [u8; size],
    pub page_id: PageId,
}


impl<const size: usize> Page<size> {
    pub const fn header_len() -> usize { core::mem::size_of::<PageHeader>() }

    pub fn new_data_page(log_sequence_number: u64, page_id: PageId) -> Self {
        let lower = Self::header_len() as u16;
        let mut page = Self {
            buf: [0; size],
            page_id,
        };

        let header_mut = page.header_mut();
        *header_mut = PageHeader::new(log_sequence_number, HeaderFlags::new(HeaderFlags::DATA), lower, size as u16);

        page
    }

    #[inline]
    pub fn header_mut(&mut self) -> &mut PageHeader {
        bytemuck::from_bytes_mut(&mut self.buf[..Self::header_len()])
    }

    #[inline]
    pub fn header(&self) -> &PageHeader {
        bytemuck::from_bytes(&self.buf[..Self::header_len()])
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
    
    
}

// tests

mod tests {
    use super::*;

    #[test]
    fn test_page_new_data_page() {
        const PAGE_SIZE: usize = 8 * 1024;
        let page = Page::<PAGE_SIZE>::new_data_page(0, PageId(0));
        assert_eq!(page.is_data(), true);
        assert_eq!(page.is_dirty(), false);
        assert_eq!(page.is_index(), false);
    }
}