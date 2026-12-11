#[implicit_fn::implicit_fn]
pub fn increment(values: [u32; 3]) -> [u32; 3] {
    values.map(_ + 1)
}

#[implicit_fn::implicit_fn]
pub fn copy(values: [&u32; 3]) -> [u32; 3] {
    values.map(*_)
}
