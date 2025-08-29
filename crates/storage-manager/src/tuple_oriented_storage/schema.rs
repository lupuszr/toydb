use crate::tuple_oriented_storage::types::ColumnIndex;

pub enum ColumnKind {
    Fixed { size: u16, align: u16 },
    Variable,
}

pub trait Schema {
    fn get_number_of_attributes(&self) -> u16;
    fn kind(&self, col_idx: ColumnIndex) -> ColumnKind;
    fn nullable(&self, col_idx: ColumnIndex) -> bool;
    fn payload_alignment(&self) -> usize;
}
