#[derive(doku::Document)]
pub struct Item<T>
where
    T: Clone,
{
    #[doku(as = "String", rename = "id", example = "42")]
    pub value: T,
}
