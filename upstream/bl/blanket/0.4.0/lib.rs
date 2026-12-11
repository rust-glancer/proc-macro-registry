#[blanket::blanket(derive(Ref))]
pub trait Describe {
    fn len(&self, scale: usize) -> usize;
}

#[blanket::blanket(default = crate::defaults)]
pub trait Format {
    fn width(&self, scale: usize) -> usize;
}

mod defaults {
    pub fn width<T: ?Sized>(_item: &T, scale: usize) -> usize {
        scale
    }
}

#[blanket::blanket(derive(Arc))]
pub trait Measure {
    fn units(&self, scale: u32) -> u32;
}

pub fn wrapped_measure<T: Measure>(item: std::sync::Arc<T>) -> u32 {
    Measure::units(&item, 2)
}
