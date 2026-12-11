use dyn_derive::dyn_trait;

#[dyn_trait]
pub trait Meta: Clone {}

#[derive(Clone)]
pub struct Source;

impl Meta for Source {}

pub fn copy(value: Box<dyn Meta>) -> Box<dyn Meta> {
    value.clone()
}

#[dyn_trait]
pub trait Measure {
    fn read(&self, scale: u32) -> u32;
}

pub struct Factory;

impl MeasureFactory for Factory {
    fn read(&self, scale: u32) -> u32 {
        scale + 1
    }
}
