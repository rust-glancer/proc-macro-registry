use mimas::{MimasEnum, MimasStruct};

#[derive(MimasEnum)]
pub enum State {
    Open,
    Closed,
}

#[derive(MimasStruct)]
pub struct Mood {
    pub active: bool,
}

pub fn descriptor(registry: &mimas::vm::Registry) -> mimas::vm::adt::ApiAdtDescriptor {
    <Mood as mimas::vm::adt::MimasAdt>::descriptor(registry)
}
