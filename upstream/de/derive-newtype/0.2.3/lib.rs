use newtype::NewType;

#[derive(NewType)]
pub struct Record<T>(Vec<T>)
where
    T: Clone;

pub fn record(values: Vec<u8>) -> Vec<u8> {
    let mut wrapper = Record::from(values);
    wrapper.push(42);
    wrapper.into_inner()
}
