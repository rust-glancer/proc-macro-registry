use default_boxed::DefaultBoxed;

#[derive(DefaultBoxed)]
pub struct Pair<T, U>(T, U);

#[derive(DefaultBoxed)]
pub struct Buffer<const N: usize> {
    pub data: [u8; N],
}

pub fn buffer() -> Box<Buffer<4096>> {
    Buffer::default_boxed()
}
