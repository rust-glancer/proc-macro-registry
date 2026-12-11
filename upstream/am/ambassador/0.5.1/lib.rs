#![allow(dead_code)]

use ambassador::{
    Delegate, delegatable_trait, delegate_remote, delegate_to_methods, delegate_to_remote_methods,
};

#[delegatable_trait]
pub trait Speak {
    fn speak(&self) -> String;
}

#[derive(Delegate)]
#[delegate(Speak)]
struct Wrapper<T>(T);

struct Text(String);

impl Speak for Text {
    fn speak(&self) -> String {
        self.0.clone()
    }
}

struct Indirect {
    value: Text,
}

#[delegate_to_methods]
#[delegate(Speak, target_ref = "inner")]
impl Indirect {
    fn inner(&self) -> &Text {
        &self.value
    }
}

mod other {
    pub struct Remote<T>(pub T);
}

use other::Remote;

#[delegate_remote]
#[delegate(Speak)]
struct Remote<T>(T);

type TextBox = Box<Text>;

#[delegate_to_remote_methods]
#[delegate(Speak, target_ref = "deref")]
impl TextBox {}

fn check(value: Wrapper<Text>, indirect: Indirect, remote: Remote<Text>, boxed: TextBox) {
    let _: String = value.speak();
    let _: String = indirect.speak();
    let _: String = remote.speak();
    let _: String = boxed.speak();
}
