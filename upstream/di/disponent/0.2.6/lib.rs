pub struct A;
pub struct B;

disponent::declare! {
    #[disponent::configure(from)]
    pub enum Choice {
        First(A),
        Second(B),
    }

    pub trait Check {
        fn count(&self) -> usize;
    }
}

impl Check for A {
    fn count(&self) -> usize {
        1
    }
}

impl Check for B {
    fn count(&self) -> usize {
        2
    }
}
