use implied_bounds::implied_bounds;

#[implied_bounds]
pub trait Convert<T: Clone> {
    fn pass(&self, value: T) -> T;
}

impl<T: Clone> Convert<T> for () {
    fn pass(&self, value: T) -> T {
        value
    }
}

pub fn copy_with<T, C: Convert<T>>(value: T, converter: &C) -> T {
    converter.pass(value.clone())
}
