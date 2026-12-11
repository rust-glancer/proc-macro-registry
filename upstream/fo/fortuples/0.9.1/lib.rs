#[fortuples::auto_impl]
#[tuples::max_size(2)]
pub trait Notify {
    fn finish();
}

pub struct One;
pub struct Two;

impl Notify for One {
    fn finish() {}
}

impl Notify for Two {
    fn finish() {}
}

pub fn notify() {
    <(One, Two)>::finish();
}
