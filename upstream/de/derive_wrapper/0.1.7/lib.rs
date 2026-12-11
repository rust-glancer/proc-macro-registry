#[derive(derive_wrapper::AsRef)]
pub struct Wrapper<T> {
    #[wrap]
    pub value: T,
    pub label: String,
}

#[derive(Debug, derive_wrapper::Display, derive_wrapper::Error, derive_wrapper::From)]
#[display_from(Debug)]
pub enum Error {
    #[derive_from]
    Code(u32),
    #[derive_from(bool)]
    Invalid,
}

#[derive(derive_wrapper::LowerHex, derive_wrapper::From)]
pub struct Mask(u32);

#[derive(derive_wrapper::Index, derive_wrapper::LowerHexIter)]
pub struct Bytes([u8; 4]);
