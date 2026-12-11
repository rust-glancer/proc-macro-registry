use inherit_methods_macro::inherit_methods;

pub struct Items(Vec<String>);

#[inherit_methods]
#[rustfmt::skip]
impl Items {
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}

pub struct Collection<T> {
    items: Vec<T>,
}

#[inherit_methods(from = "self.items")]
#[rustfmt::skip]
impl<T> Collection<T> {
    pub fn push(&mut self, item: T);
    pub fn pop(&mut self) -> Option<T>;
}
