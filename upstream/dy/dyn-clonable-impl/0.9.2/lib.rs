#![allow(dead_code)]

use dyn_clonable::clonable;

#[clonable]
pub trait Action: Send + Clone + Sync {
    fn value(&self) -> u8;
}

#[clonable]
trait Item<T: Clone>: std::clone::Clone {
    fn item(&self) -> T;
}

#[derive(Clone)]
struct Button(u8);

impl Action for Button {
    fn value(&self) -> u8 {
        self.0
    }
}

impl Item<u8> for Button {
    fn item(&self) -> u8 {
        self.0
    }
}

fn check() {
    let action: Box<dyn Action> = Box::new(Button(1));
    let _: Box<dyn Action> = action.clone();
    let item: Box<dyn Item<u8>> = Box::new(Button(5));
    let _: Box<dyn Item<u8>> = item.clone();
}
