use core::panic;

use crate::tuple_oriented_storage::{plan::Plan, schema::Schema, types::ColumnIndex};

pub struct PlanBuilder<S: Schema> {
    schema: S,
}

impl<S: Schema> PlanBuilder<S> {
    pub fn new(schema: S) -> Self {
        Self { schema }
    }

    pub fn build_plan(&self) -> Plan {
        let schema = &self.schema;
        let number_of_attributes = self.schema.get_number_of_attributes();
        let payload_alignment = self.schema.payload_alignment();

        let mut fixed_col2 = Vec::new();
        let mut fixed_col4 = Vec::new();
        let mut fixed_col8 = Vec::new();
        let mut variable_col = Vec::new();

        for i in 0..number_of_attributes {
            match schema.kind(ColumnIndex(i)) {
                super::schema::ColumnKind::Fixed { size, .. } => match size as usize {
                    2 => {
                        fixed_col2.push(ColumnIndex(i));
                    }
                    4 => {
                        fixed_col4.push(ColumnIndex(i));
                    }
                    8 => {
                        fixed_col8.push(ColumnIndex(i));
                    }
                    s => panic!("unsoported fixed size {}", s),
                },
                super::schema::ColumnKind::Variable => {
                    variable_col.push(ColumnIndex(i));
                }
            }
        }

        let nullable: Vec<bool> = (0..number_of_attributes)
            .map(|index| schema.nullable(ColumnIndex(index)))
            .collect();

        let destination_offset = vec![ColumnIndex(0); number_of_attributes as usize];
        let has_varlen = !variable_col.is_empty();
        Plan {
            number_of_attributes,
            payload_alignment,
            nullable,
            fixed_col2,
            fixed_col4,
            fixed_col8,
            variable_col,
            destination_offset,
            fixed_stride: 0,
            has_varlen,
        }
    }
}
