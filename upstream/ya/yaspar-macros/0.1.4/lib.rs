#[yaspar_macros::delegatable_trait]
pub trait Greet {
    fn hello(&self) -> String;
    fn goodbye(&self) -> String;
}

pub struct Inner;

impl Greet for Inner {
    fn hello(&self) -> String {
        String::from("hello")
    }

    fn goodbye(&self) -> String {
        String::from("goodbye")
    }
}

pub struct Wrapper {
    pub inner: Inner,
}

#[yaspar_macros::delegate_trait(target = inner)]
impl Greet for Wrapper {
    fn hello(&self) -> String {
        String::from("overridden")
    }
}
