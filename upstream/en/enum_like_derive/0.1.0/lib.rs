extern crate enum_like;
extern crate enum_like_derive;

#[derive(enum_like_derive::EnumLike)]
pub enum Mode {
    Off = 10,
    On = 21,
}
