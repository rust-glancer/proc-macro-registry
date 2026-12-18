use macro_rules_attribute::{apply, derive as decorate, macro_rules_derive};

macro_rules! wrap {
    (pub struct $name:ident;) => {
        pub struct $name;
        add_method! { pub struct $name; }
    };
}

macro_rules! add_method {
    (pub struct $name:ident;) => {
        impl $name {
            pub fn value() -> u32 {
                42
            }
        }
    };
}

#[apply(wrap!)]
pub struct Applied;

#[macro_rules_derive(add_method!)]
pub struct Derived;

#[decorate(add_method!, Clone, Debug)]
pub struct Mixed;

pub fn read_values() -> (u32, u32, u32) {
    (Applied::value(), Derived::value(), Mixed::value())
}
