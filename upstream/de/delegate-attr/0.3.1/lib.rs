use delegate_attr::delegate;

pub struct Values<T>(Vec<T>);

#[delegate(self.0)]
impl<T> Values<T> {
    pub fn push(&mut self, value: T) {}

    pub fn len(&self) -> usize {}
}

impl<T> Values<T> {
    #[delegate(self.0)]
    #[call(len)]
    #[into]
    pub fn count(&self) -> usize {}
}
