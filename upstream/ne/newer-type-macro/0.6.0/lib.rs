use newer_type::{announce::announce, implement};

#[announce(announce = ::newer_type::announce)]
pub trait Label {
    fn label(&self) -> u32;
}

impl Label for u32 {
    fn label(&self) -> u32 {
        *self
    }
}

#[implement(Label)]
pub struct Wrap(pub u32);

pub fn read(wrapper: &Wrap) -> u32 {
    wrapper.label()
}
