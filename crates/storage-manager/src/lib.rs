use std::collections::HashMap;

pub mod tuple_oriented_storage;
pub mod buffer_pool;

pub struct StorageManager {}

pub struct PageId(u32);

pub trait PageMetadata {
    fn get_page_id(&self) -> PageId;
    fn set_page_id(&mut self, page_id: PageId);
}

pub struct PageSchema {}

pub struct EncodingMeta {}

pub struct PageHeader {
    page_size: u32,
    checksum: u128,
    encoding_meta: EncodingMeta,
    schema: PageSchema,
}

// page size is 4096 bytes
pub struct Page<PM: PageMetadata> {
    pub page_header: PageHeader,
    pub page_id: PageId,
    pub data: [u8; 4096],
    pub metadata: PM,
}

// trait HeapFile {
//     fn create(file_name: &str) -> Self;
//     fn get(file_name: &str) -> Self;
//     fn write(file_name: &str, page: &Page<PM>) -> Result<(), Error>;
//     fn read(file_name: &str, page_id: PageId) -> Result<Page<PM>, Error>;
//     fn delete(file_name: &str, page_id: PageId) -> Result<(), Error>;
// }

struct HeapFile {
    file_name: String,
    page_directory: PageDirectory,
}

type Offset = u32;
type PageDirectory = HashMap<Offset, PageId>;

// the page minimal block write needs to be atomic

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_database_operations() {}
}
