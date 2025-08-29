pub trait RowVals<'a> {
    fn get(&'a self, i: usize) -> Option<&'a [u8]>;
}