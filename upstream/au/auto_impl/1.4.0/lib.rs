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

#[implement_for(&mut, Box)]
pub trait Store<T = u16>: Send
where
    T: Clone,
{
    fn read(&self) -> Self::Item;
    type Item: Clone;
    fn write(&mut self, value: T);
    const SIZE: usize;
}

impl Store for Item {
    type Item = String;
    const SIZE: usize = 1;

    fn read(&self) -> Self::Item {
        String::new()
    }

    fn write(&mut self, _: u16) {}
}

fn update<S: Store<u16>>(mut store: S) -> S::Item {
    store.write(2);
    store.read()
}

pub fn update_item(item: &mut Item) {
    let current = update(item);
    let _: String = current;
    let _: String = update(Box::new(Item));
}

#[auto_impl::auto_impl(&)]
pub trait Info {
    fn name(&self) -> String;

    #[auto_impl(keep_default_for(&))]
    fn reset(&mut self) {}
}

#[implement_for(Fn)]
pub trait View<T> {
    fn apply<'a>(&self, value: &'a T) -> &'a T;
}

pub fn use_view(handler: impl View<u32>, input: &u32) -> &u32 {
    handler.apply(input)
}

#[implement_for(Box)]
pub trait Consume {
    fn take(self) -> String;
}

#[implement_for(Arc, &, Rc, Box)]
pub trait Tag {
    fn tag(&self) -> u8 {
        1
    }
}
