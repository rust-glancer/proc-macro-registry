use dtype_variant::{DType, EnumVariantDowncast};

dtype_variant::build_dtype_tokens!([Named]);

#[derive(DType)]
pub enum Data {
    Empty,
    Count(u32),
}

pub fn count() -> Option<u32> {
    <Data as EnumVariantDowncast<CountVariant>>::downcast(Data::from(3u32))
}

pub fn token() -> NamedVariant {
    NamedVariant
}
