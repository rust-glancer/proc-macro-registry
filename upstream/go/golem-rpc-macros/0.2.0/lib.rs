use serde_json::{Error, Value};

pub trait Setting: 'static {
    type Item;
    const NAME: &'static str;
    const DESC: &'static str;
    const VALIDATION_DESC: &'static str;

    fn to_value(item: &Self::Item) -> Result<Value, Error>;
    fn from_value(value: &Value) -> Result<Self::Item, Error>;
}

pub trait DynamicSetting {}

impl<T: Setting> DynamicSetting for T {}

golem_rpc_macros::gen_settings! {
    struct Display {
        /// The theme to use.
        theme: String,
        zoom: f64,
    }
}
