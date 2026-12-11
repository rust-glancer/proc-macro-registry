extern crate uncon;
#[macro_use]
extern crate uncon_derive;

use uncon::FromUnchecked;

#[derive(FromUnchecked)]
pub struct Wrapper {
    pub value: u8,
}

#[derive(FromUnchecked)]
#[uncon(impl_from, other(u16, usize))]
#[repr(u8)]
pub enum Flag {
    First,
    Second,
}

pub fn check_traits() {
    fn unchecked<T: FromUnchecked<u8>>() {}
    fn checked<T: From<u16>>() {}
    unchecked::<Wrapper>();
    checked::<Flag>();
}
