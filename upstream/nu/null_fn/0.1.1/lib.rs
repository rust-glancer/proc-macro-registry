#[null_fn::null_fn]
pub static CALLBACK: unsafe fn() = ();

#[null_fn::null_fn]
pub static mut MUTABLE_CALLBACK: unsafe fn() = ();

pub fn verify() -> unsafe fn() {
    CALLBACK
}
