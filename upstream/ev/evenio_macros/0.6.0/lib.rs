use evenio::prelude::{Component, GlobalEvent, HandlerParam, Query, Receiver, TargetedEvent};

#[derive(Component)]
#[component(immutable)]
pub struct Count(pub u32);

#[derive(GlobalEvent)]
pub struct Ping<'a>(pub &'a str);

#[derive(TargetedEvent)]
#[event(immutable)]
pub enum Update {
    Changed,
}

#[derive(Query)]
pub struct View<'a> {
    pub count: &'a Count,
}

#[derive(HandlerParam)]
pub struct Param<'a> {
    pub receiver: Receiver<'a, Ping<'static>>,
}

macro_rules! identity_items {
    ($($name:ident),*) => {};
}

evenio_macros::all_tuples!(identity_items, 0, 3, A);
