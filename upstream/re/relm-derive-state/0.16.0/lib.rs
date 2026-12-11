#![feature(fn_traits, unboxed_closures)]

#[macro_use]
extern crate relm_derive_state;
extern crate relm_state;

use self::Button::Click;
use relm_state::{DisplayVariant, IntoOption};

#[derive(Msg)]
pub enum Message {
    Start,
    Job(String),
}

#[derive(SimpleMsg)]
pub enum Button {
    Click,
}

pub fn describe(message: Message) -> (&'static str, Option<Message>) {
    (message.display_variant(), message.into_option())
}

pub fn click() -> Button {
    Button::Click(())
}
