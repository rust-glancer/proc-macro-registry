use unstringify::unstringify;

unstringify!(stringify! {
    pub struct Header;
});

pub fn value() -> u32 {
    unstringify!(concat!(stringify!(3), stringify!(+ 4)))
}
