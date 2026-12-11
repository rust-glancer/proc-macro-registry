#![allow(dead_code)]

use std::fmt::Display;

#[derive(enum_display_derive::Display)]
enum Message {
    Ready,
    Empty(),
    Code(u16),
}

fn check() {
    let _: String = Message::Ready.to_string();
    let _: String = Message::Empty().to_string();
    let _: String = Message::Code(8).to_string();
}
