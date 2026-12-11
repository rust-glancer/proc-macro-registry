use cdr_encoding_size::{CdrEncodingMaxSize, CdrEncodingSize as Bound};

#[derive(Bound)]
pub struct Record<T: Copy> {
    flag: u8,
    value: T,
}

#[derive(Bound)]
pub struct Empty;

#[test]
fn size_is_the_sum_of_unaligned_fields() {
    assert_eq!(
        Record::<u16>::cdr_encoding_max_size(),
        CdrEncodingMaxSize::Bytes(3)
    );
    assert_eq!(Empty::cdr_encoding_max_size(), CdrEncodingMaxSize::Bytes(0));
}

#[derive(Bound)]
pub struct Packet<T, const N: usize>([T; N]);

pub fn array_size() -> CdrEncodingMaxSize {
    Packet::<u16, 4>::cdr_encoding_max_size()
}
