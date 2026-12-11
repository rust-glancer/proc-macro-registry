use cglue::{
    as_mut, as_ref, cast, cglue_forward, cglue_impl_group, cglue_trait, cglue_trait_group,
};
use cglue::{group_obj, into, trait_obj};

#[cglue_trait]
pub trait Counter {
    fn count(&self) -> u32;
}

#[cglue_trait]
pub trait Increment {
    fn advance(&mut self);
}

pub struct Value(u32);

impl Counter for Value {
    fn count(&self) -> u32 {
        self.0
    }
}

impl Increment for Value {
    fn advance(&mut self) {
        self.0 += 1;
    }
}

cglue_trait_group!(CounterGroup, Counter, { Increment });
cglue_impl_group!(Value, CounterGroup, Increment);

#[cglue_forward]
pub trait Label {
    fn label(&self) -> u32;
}

impl Label for Value {
    fn label(&self) -> u32 {
        self.0
    }
}

pub fn check(value: &Value) -> u32 {
    let reference: CounterRef<'_> = trait_obj!(value as Counter);
    let label = cglue::forward::Fwd(value);
    let mut group = group_obj!(Value(1) as CounterGroup);
    let _ = as_ref!(&group impl Increment);
    let _ = as_mut!(&mut group impl Increment);
    let _ = cast!(group impl Increment);
    let group = group_obj!(Value(1) as CounterGroup);
    let _ = into!(group impl Increment);
    reference.count() + label.label()
}
