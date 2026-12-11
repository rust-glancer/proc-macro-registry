use derive_name::{Name, VariantName};

#[derive(Name, VariantName)]
pub enum Request {
    Empty,
    Tuple(),
    Data(u32),
    Record { value: u32 },
}

#[derive(Name)]
pub union Storage {
    pub integer: u32,
    pub decimal: f32,
}

pub fn witness() -> (&'static str, &'static str, &'static str) {
    (
        Request::name(),
        Request::Data(4).variant_name(),
        Storage::name(),
    )
}
