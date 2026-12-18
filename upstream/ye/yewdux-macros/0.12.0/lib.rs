use std::rc::Rc;

use yewdux::prelude::*;

#[derive(Default, PartialEq, Store)]
pub struct Source(u32);

#[derive(Default, PartialEq, Store)]
#[store(derived_from(Source))]
pub struct Mirror(u32);

impl yewdux::derived_from::DerivedFrom<Source> for Mirror {
    fn on_change(&self, source: Rc<Source>) -> Self {
        Self(source.0)
    }
}
