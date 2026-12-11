use derive_with::With;

#[derive(With)]
pub struct Data {
    pub items: Vec<u8>,
    pub count: usize,
}

#[derive(With)]
pub struct Generic<T> {
    pub value: T,
}

#[derive(With)]
#[with(0)]
pub struct Text(pub String);

pub fn exercise(value: Data) -> (Data, Generic<u8>, Text) {
    (
        value.with_items(vec![1, 2]).with_count(2),
        Generic { value: "" }.with_value(0u8),
        Text(String::new()).with_0("text"),
    )
}
