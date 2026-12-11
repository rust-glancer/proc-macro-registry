use observer_attribute::Resulty;

pub trait Resulty {}

#[derive(Resulty)]
pub struct Record {
    pub count: usize,
}
