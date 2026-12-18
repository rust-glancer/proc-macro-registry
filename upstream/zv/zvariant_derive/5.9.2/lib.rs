use zvariant::{Signature, Type, signature as sig};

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
#[zbus(crate = "zvariant")]
pub struct CustomPath(pub u16);

pub const FRAME: &Signature = Frame::SIGNATURE;
pub const STATUS: &Signature = Status::SIGNATURE;
pub const CUSTOM: &Signature = CustomPath::SIGNATURE;

#[derive(zvariant::SerializeDict, zvariant::DeserializeDict, Type)]
#[zbus(signature = "dict", deny_unknown_fields)]
pub struct Settings {
    #[zbus(rename = "Name")]
    pub name: String,
}

pub fn dict_impls<T>()
where
    T: zvariant::export::serde::Serialize + for<'de> zvariant::export::serde::Deserialize<'de>,
{
}

#[derive(zvariant::Value, zvariant::OwnedValue)]
pub struct Name(pub String);

pub fn borrowed(value: zvariant::Value<'static>) -> Result<Name, zvariant::Error> {
    value.try_into()
}

pub fn owned(value: Name) -> Result<zvariant::OwnedValue, zvariant::Error> {
    value.try_into()
}

pub fn check_settings() {
    dict_impls::<Settings>();
}

pub const BYTES: Signature = sig!("ay");
pub const STRUCTURE: Signature = sig!("(su)");

#[derive(Type)]
pub struct Wrapped<T: Type>(T);

pub const WRAPPED: &Signature = Wrapped::<u32>::SIGNATURE;
