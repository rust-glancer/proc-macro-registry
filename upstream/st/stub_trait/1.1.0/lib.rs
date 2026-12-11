use stub_trait::stub;

#[stub]
pub trait Animal {
    fn feed(&self, quantity: usize) -> &str;
}

#[stub]
pub trait Store {
    fn get(&self, index: usize) -> u32;
    fn flush(&self);
}
