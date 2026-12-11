use zgvariant::{Signature, Type, signature as sig};

pub const TEXT: Signature = sig!("s");
pub const PROPERTIES: Signature = sig!("a{sv}");

#[derive(Type)]
pub struct Frame {
    pub code: u16,
    pub id: u64,
}

#[derive(Type)]
#[zvariant(signature = "s")]
pub enum Status {
    Up,
    Down,
}

#[derive(Type)]
#[zgvariant(crate = "zgvariant")]
pub struct CustomPath(pub u16);

pub const FRAME: &Signature = Frame::SIGNATURE;
pub const STATUS: &Signature = Status::SIGNATURE;
pub const CUSTOM: &Signature = CustomPath::SIGNATURE;

#[derive(zgvariant::SerializeDict, zgvariant::DeserializeDict, Type)]
#[zgvariant(signature = "dict", deny_unknown_fields)]
pub struct Settings {
    #[zgvariant(rename = "Name")]
    pub name: String,
}

pub fn dict_impls<T>()
where
    T: zgvariant::export::serde::Serialize + for<'de> zgvariant::export::serde::Deserialize<'de>,
{
}

#[derive(zgvariant::Variant, zgvariant::OwnedVariant)]
pub struct Name(pub String);

pub fn borrowed(value: zgvariant::Variant<'static>) -> Result<Name, zgvariant::Error> {
    value.try_into()
}

pub fn owned(value: Name) -> Result<zgvariant::OwnedVariant, zgvariant::Error> {
    value.try_into()
}

pub fn check_settings() {
    dict_impls::<Settings>();
}
