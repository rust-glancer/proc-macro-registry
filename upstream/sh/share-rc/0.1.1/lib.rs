use share_rc::share;
use std::rc::Rc;

pub fn capture(data: Rc<u8>) -> impl Future<Output = u8> {
    share!(async { *take!(data.clone()) })
}

pub fn closure() -> impl Fn(u8, u8) -> u8 {
    share!(|x, y| { x + y })
}
