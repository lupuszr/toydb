use std::collections::HashMap;
use bytemuck::{Pod, TransparentWrapper, Zeroable};

use crate::tuple_oriented_storage::{page_header::PageHeader, slot::Slot};
pub mod slot;
pub mod page_header;
pub mod header_flags;
pub mod page;
pub mod tuple;
pub mod schema;
pub mod plan_builder;
pub mod plan;
pub mod types;
pub mod row_vals;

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


// trait HeapFile {
//     fn create(file_name: &str) -> Self;
//     fn get(file_name: &str) -> Self;
//     fn write(file_name: &str, page: &Page<PM>) -> Result<(), Error>;
//     fn read(file_name: &str, page_id: PageId) -> Result<Page<PM>, Error>;
//     fn delete(file_name: &str, page_id: PageId) -> Result<(), Error>;
// }

// struct HeapFile {
//     file_name: String,
//     page_directory: PageDirectory,
// }

type Offset = u32;
// type PageDirectory = HashMap<Offset, PageId>;

// the page minimal block write needs to be atomic

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_database_operations() {}
}
