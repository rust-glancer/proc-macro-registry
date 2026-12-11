#[dyn_safe::dyn_safe(true)]
pub trait Read {
    fn read(&self);
}

#[dyn_safe::dyn_safe(false)]
pub trait Factory: Send + Sync {
    fn new() -> Self;
}
