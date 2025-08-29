use bytemuck::{Pod, TransparentWrapper, Zeroable};

use crate::tuple_oriented_storage::header_flags::HeaderFlags;

// PageHeader is 128 bit it contains the following fields:
// - log_sequence_number: 8B
// - header_flags: 2B
// - lower: 2B offset to end of slot directory (grows downward)
// - upper: 2B offset to start of tuple data (grows upward)
// - _unused: 2B unused space for future use
/// Represents the header of a page in the tuple-oriented storage.
///
/// This struct contains metadata about the page, including its LSN,
/// flags, and pointers to the slot directory and tuple data.
#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct PageHeader {
    /// The Log Sequence Number (LSN) of the last operation that modified this page.
    /// Used for recovery and consistency checks.
    log_sequence_number: u64, // 8B
    /// Flags indicating various states or properties of the page header.
    pub header_flags: HeaderFlags, // 2B
    /// Offset from the start of the page to the end of the slot directory.
    /// The slot directory grows downwards from `lower`.
    pub lower: u16, // 2B offset to end of slot directory (grows downward)
    /// Offset from the start of the page to the beginning of the tuple data area.
    /// The tuple data grows upwards from `upper`.
    pub upper: u16, // 2B offset to start of tuple data (grows upward)
    /// Unused bytes for future expansion or alignment.
    pub _unused: u16,
}

impl PageHeader {
    pub fn new(
        log_sequence_number: u64,
        header_flags: HeaderFlags,
        lower: u16,
        upper: u16,
    ) -> Self {
        Self {
            log_sequence_number,
            header_flags,
            lower,
            upper,
            _unused: 0,
        }
    }

    pub fn set_log_sequence_number(&mut self, log_sequence_number: u64) {
        self.log_sequence_number = log_sequence_number;
    }

    pub fn set_header_flags(&mut self, header_flags: HeaderFlags) {
        self.header_flags = header_flags;
    }

    pub fn set_lower(&mut self, lower: u16) {
        self.lower = lower;
    }

    pub fn set_upper(&mut self, upper: u16) {
        self.upper = upper;
    }
}

// tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_header_new() {
        let page_header = PageHeader::new(0, HeaderFlags::DATA, 0, 0);
        assert_eq!(page_header.log_sequence_number, 0);
        assert_eq!(page_header.header_flags, HeaderFlags::DATA);
        assert_eq!(page_header.lower, 0);
        assert_eq!(page_header.upper, 0);
    }

    #[test]
    fn test_page_header_set_log_sequence_number() {
        let mut page_header = PageHeader::new(0, HeaderFlags::EMPTY, 0, 0);
        page_header.set_log_sequence_number(1);
        assert_eq!(page_header.log_sequence_number, 1);
    }

    #[test]
    fn test_page_header_set_header_flags() {
        let mut page_header = PageHeader::new(0, HeaderFlags::EMPTY, 0, 0);
        page_header.set_header_flags(HeaderFlags::DATA);
        assert_eq!(page_header.header_flags, HeaderFlags::DATA);
    }

    #[test]
    fn test_page_header_set_lower() {
        let mut page_header = PageHeader::new(0, HeaderFlags::EMPTY, 0, 0);
        page_header.set_lower(1);
        assert_eq!(page_header.lower, 1);
    }

    #[test]
    fn test_page_header_set_upper() {
        let mut page_header = PageHeader::new(0, HeaderFlags::EMPTY, 0, 0);
        page_header.set_upper(1);
        assert_eq!(page_header.upper, 1);
    }
}
