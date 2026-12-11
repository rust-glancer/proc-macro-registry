use cgp_fork::prelude::*;

#[cgp_type]
pub trait HasName {
    type Name: Clone;
}

pub type Row = Product![u32, bool];
pub type Choice = Sum![u32, bool];
pub type Fields = Struct![u32, bool];

pub fn row() -> Row {
    product![42_u32, true]
}

pub fn provide_name<Context>() -> <UseType<String> as NameTypeProvider<Context>>::Name {
    String::new()
}
