use valu3::prelude::{
    FromValue, FromValueBehavior, PrimitiveType, ToJson, ToJsonBehavior, ToValue, ToValueBehavior,
    Value,
};

#[derive(FromValue, ToValue, ToJson)]
pub struct Entry {
    pub name: String,
}

#[derive(FromValue, ToValue)]
pub enum State {
    Empty,
    Ready,
}
