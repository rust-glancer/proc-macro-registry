use impl_sim::{impl_sim_derive, impl_sim_fn};

macro_rules! ostatln {
    ($($message:tt)*) => {};
}

pub trait Sim {
    fn step_callback(&mut self, pause: i32);
    fn start_callback(&mut self);
}

pub struct Core;
pub struct Wrapper(Core);

impl Core {
    fn step_callback(&mut self, _pause: i32) {}
    fn start_callback(&mut self) {}
}

impl Wrapper {
    fn super_mut(&mut self) -> &mut Core {
        &mut self.0
    }
}

#[impl_sim_derive(step_callback)]
impl Sim for Wrapper {
    impl_sim_fn!(start_callback);
}
