use bind::bind;

pub fn length(value: String) -> impl Fn() -> usize {
    bind!((value) move || value.len())
}

pub fn at_call_time(value: &str) -> usize {
    let format = bind!((value.to_owned()) || value.len());
    format()
}
