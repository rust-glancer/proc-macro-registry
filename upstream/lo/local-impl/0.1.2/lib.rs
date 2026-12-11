use local_impl::local_impl;

#[local_impl]
impl TextExt for str {
    fn is_nonempty(&self) -> bool {
        !self.is_empty()
    }
}

#[local_impl]
impl<T: Default> VecExt for Vec<T> {
    fn entry_count(&self) -> usize {
        self.len()
    }
}

pub fn example(text: &str, values: &Vec<u32>) -> (bool, usize) {
    (text.is_nonempty(), values.entry_count())
}
