use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Copy, Clone, inquire_derive::Selectable)]
pub enum Flavor {
    Mild,
    Hot,
}

impl Display for Flavor {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        write!(formatter, "{self:?}")
    }
}

pub fn choose(label: &str) -> inquire::Select<'_, Flavor> {
    Flavor::select(label)
}
