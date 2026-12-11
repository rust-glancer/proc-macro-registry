use evmap_derive::ShallowCopy;

#[derive(ShallowCopy)]
pub struct Item<T> {
    pub data: T,
}

#[derive(ShallowCopy)]
pub struct Label(pub String);

#[derive(ShallowCopy)]
pub enum OptionValue<T> {
    Value(T),
    Other,
}
