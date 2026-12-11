use named_item_derive::NamedItem;
use std::borrow::Cow;

pub enum NameError {
    EmptyName,
}

pub trait Named {
    fn name(&self) -> Cow<'_, str>;
}

pub trait DefaultName {
    fn default_name() -> Cow<'static, str>;
}

pub trait SetName {
    fn set_name(&mut self, name: &str) -> Result<(), NameError>;
}

pub trait ResetName: SetName + DefaultName {}

pub trait NameHistory {
    fn add_name_to_history(&mut self, name: &str);
    fn name_history(&self) -> Vec<Cow<'_, str>>;
}

pub trait NamedAlias {
    fn add_alias(&mut self, alias: &str);
    fn aliases(&self) -> Vec<Cow<'_, str>>;
    fn clear_aliases(&mut self);
}

#[derive(NamedItem)]
#[named_item(default_name = "sample", aliases = "true", history = "true")]
pub struct Item {
    name: String,
    aliases: Vec<String>,
    name_history: Vec<String>,
}
