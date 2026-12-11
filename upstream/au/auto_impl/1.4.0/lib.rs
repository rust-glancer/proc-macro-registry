use auto_impl::auto_impl as implement_for;

#[implement_for(&, Box)]
pub trait Label {
    type Text;
    const WIDTH: u32;
    fn label(&self, long: bool) -> Self::Text;
}

pub struct Item;

impl Label for Item {
    type Text = String;
    const WIDTH: u32 = 3;

    fn label(&self, long: bool) -> Self::Text {
        long.to_string()
    }
}

pub fn label<T: Label<Text = String>>(value: T) -> String {
    value.label(false)
}

pub fn use_proxies(item: &Item) -> (String, String) {
    (label(item), label(Box::new(Item)))
}

#[auto_impl::auto_impl(Fn)]
pub trait Transform {
    fn transform(&self, input: u32) -> String;
}

pub fn with_transform(transform: impl Transform) -> String {
    transform.transform(2)
}

pub fn use_closure() -> String {
    with_transform(|input: u32| input.to_string())
}

#[implement_for(Box)]
pub trait Counter {
    fn tick(&mut self) -> u64;
}

#[implement_for(&mut)]
pub trait Current {
    fn current(&self) -> u64;
}

pub fn advance(mut counter: Box<dyn Counter>) -> u64 {
    fn tick<T: Counter>(counter: &mut T) -> u64 {
        counter.tick()
    }
    tick(&mut counter)
}

pub fn read_current(current: &mut dyn Current) -> u64 {
    fn read_inner(value: impl Current) -> u64 {
        value.current()
    }
    read_inner(current)
}
