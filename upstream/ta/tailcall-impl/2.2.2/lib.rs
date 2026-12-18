use tailcall::tailcall;

#[tailcall]
pub fn countdown(n: u32) -> u32 {
    if n == 0 {
        0
    } else {
        tailcall::call!(countdown(n - 1))
    }
}

pub fn thunk(n: u32) -> tailcall::runtime::Thunk<'static, u32> {
    __tailcall_build_countdown_thunk(n)
}
