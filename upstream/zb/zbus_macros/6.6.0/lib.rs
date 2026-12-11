use zbus::{DBusError as BusError, Signature, Type, signature as sig};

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
#[zbus(crate = "zbus::wire")]
pub struct CustomPath(pub u16);

pub const FRAME: &Signature = Frame::SIGNATURE;
pub const STATUS: &Signature = Status::SIGNATURE;
pub const CUSTOM: &Signature = CustomPath::SIGNATURE;

#[derive(Debug, BusError)]
#[zbus(prefix = "org.example")]
pub enum MyError {
    #[zbus(error)]
    External(zbus::Error),
    #[zbus(name = "NoEntry")]
    Missing,
}

#[derive(Debug, BusError)]
#[zbus(impl_display = false)]
pub enum NoDisplay {
    Missing,
}

impl core::fmt::Display for NoDisplay {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("missing")
    }
}

pub fn wrap(error: zbus::Error) -> MyError {
    error.into()
}

#[derive(zbus::SerializeDict, zbus::DeserializeDict, Type)]
#[zbus(signature = "dict", deny_unknown_fields)]
pub struct Settings {
    #[zbus(rename = "Name")]
    pub name: String,
}

pub fn dict_impls<T>()
where
    T: zbus::wire::export::serde::Serialize + for<'de> zbus::wire::export::serde::Deserialize<'de>,
{
}

#[derive(zbus::Variant, zbus::OwnedVariant)]
pub struct Name(pub String);

pub fn borrowed(value: zbus::Variant<'_>) -> Result<Name, zbus::wire::Error> {
    value.try_into()
}

pub fn owned(value: Name) -> Result<zbus::OwnedVariant, zbus::wire::Error> {
    value.try_into()
}

pub fn check_settings() {
    dict_impls::<Settings>();
}

#[zbus::proxy(interface = "org.example.Counter")]
pub trait Counter {
    fn value(&self) -> zbus::Result<u32>;
    fn increment(&self, by: u16) -> zbus::Result<()>;
}

pub async fn counter_value(
    conn: &zbus::Connection,
    destination: &str,
    path: &str,
) -> zbus::Result<u32> {
    let proxy = CounterProxy::new(conn, destination, path).await?;
    proxy.increment(1).await?;
    proxy.value().await
}
