#[macro_export]
macro_rules! register {
    ($name:ident) => {
        pub const COUNT: fn() -> u32 = $name;
    };
}

#[domacro::domacro(crate::register)]
pub fn count() -> u32 {
    1
}
