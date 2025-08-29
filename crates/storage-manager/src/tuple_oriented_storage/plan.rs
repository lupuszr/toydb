use crate::tuple_oriented_storage::{row_vals::RowVals, types::ColumnIndex};

pub struct Plan {
    pub number_of_attributes: u16,
    pub payload_alignment: usize,
    pub nullable: Vec<bool>,

    pub fixed_col2: Vec<ColumnIndex>,
    pub fixed_col4: Vec<ColumnIndex>,
    pub fixed_col8: Vec<ColumnIndex>,
    pub variable_col: Vec<ColumnIndex>,

    pub destination_offset: Vec<ColumnIndex>,

    pub fixed_stride: usize,
    pub has_varlen: bool,
}

impl Plan {
    pub fn serialize_tuple_with_offsets<'a, R: RowVals<'a>>(&self, row: &R) -> Vec<u8> {
        todo!()
    }
}
