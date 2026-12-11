use ulib::UniversalCopy;

#[derive(Clone, UniversalCopy)]
pub struct Label<'a, T: Clone> {
    pub text: &'a str,
    pub value: T,
}

#[derive(Clone, UniversalCopy)]
pub enum Record<const N: usize> {
    Empty,
    Bytes([u8; N]),
}

pub fn copy_label<'a>(label: &Label<'a, u32>) -> Label<'a, u32> {
    *label
}

pub fn copy_record<const N: usize>(record: &Record<N>) -> Record<N> {
    *record
}
