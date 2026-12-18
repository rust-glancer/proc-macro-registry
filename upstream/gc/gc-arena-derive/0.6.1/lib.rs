use gc_arena::{Collect, Gc};

#[derive(Collect)]
#[collect(no_drop)]
pub struct Root<'gc> {
    pub value: Gc<'gc, u32>,
    #[collect(require_static)]
    pub generation: u32,
}

#[derive(Collect)]
#[collect(require_static)]
pub struct Fixed(pub u32);

pub fn accepts_collect<'gc, T: Collect<'gc>>() {}

pub fn check_root<'gc>() {
    accepts_collect::<'gc, Root<'gc>>();
}
