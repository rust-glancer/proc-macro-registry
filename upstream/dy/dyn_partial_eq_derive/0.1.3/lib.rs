extern crate self as dyn_partial_eq;

pub trait DynPartialEq {
    fn box_eq(&self, other: &dyn core::any::Any) -> bool;
    fn as_any(&self) -> &dyn core::any::Any;
}

#[dyn_partial_eq_derive::dyn_partial_eq]
pub trait Label: Send + Sync {
    fn name(&self) -> &str;
}

#[derive(PartialEq, dyn_partial_eq_derive::DynPartialEq)]
pub struct Record(pub &'static str);

impl Label for Record {
    fn name(&self) -> &str {
        self.0
    }
}

pub fn equal(left: &dyn Label, right: &dyn Label) -> bool {
    left == right
}
