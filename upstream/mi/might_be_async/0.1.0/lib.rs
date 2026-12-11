#[might_be_async::func("asynchronous")]
pub fn compute(n: usize) -> usize {
    n + 1
}

#[might_be_async::func("asynchronous")]
pub fn call() -> usize {
    might_be_async::invoke!("asynchronous" => compute(2))
}

pub fn select() -> usize {
    might_be_async::select!("asynchronous" => { 2 } else ! => { 1 })
}
