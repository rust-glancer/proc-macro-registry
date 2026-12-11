use atomig::{Atom, AtomInteger, AtomLogic};

#[derive(Clone, Copy, Atom)]
pub struct Wrapper<T: Atom> {
    pub value: T,
}

#[derive(Clone, Copy, Atom, AtomInteger, AtomLogic)]
pub struct Counter(pub u32);

#[derive(Clone, Copy, Atom)]
#[repr(u8)]
pub enum Power {
    Off = 1,
    On = 4,
}
