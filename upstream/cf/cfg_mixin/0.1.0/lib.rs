#[cfg_mixin::cfg_mixin(feature = "wire")]
#[derive(Debug)]
pub struct Key {
    #[on(doc = "Wire ID", allow(dead_code))]
    id: u32,
    #[off(doc = "Local label")]
    label: String,
}

pub fn key() -> Key {
    Key {
        id: 1,
        label: "local".to_owned(),
    }
}

#[cfg_mixin::cfg_mixin(unix)]
pub struct Value<T>
where
    T: Clone,
{
    #[on(doc = "extra field")]
    field: T,
}
