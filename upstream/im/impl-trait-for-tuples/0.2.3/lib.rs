use impl_trait_for_tuples::impl_for_tuples;

#[impl_for_tuples(4)]
pub trait Notify {
    fn notify(&self);
}

pub struct Listener;

impl Notify for Listener {
    fn notify(&self) {}
}

pub fn notify_first_pair() {
    (Listener, Listener).notify();
}

pub trait Check {
    fn check(&self) -> Result<(), ()>;
}

#[impl_for_tuples(1, 5)]
impl Check for Tuple {
    fn check(&self) -> Result<(), ()> {
        for_tuples!(#(Tuple.check()?;)*);
        Ok(())
    }
}

impl Check for Listener {
    fn check(&self) -> Result<(), ()> {
        Ok(())
    }
}

pub fn check_pair() -> Result<(), ()> {
    (Listener, Listener).check()
}
