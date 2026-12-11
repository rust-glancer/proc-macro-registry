use enum_tag::EnumTag;

#[derive(EnumTag)]
pub enum Entry<T> {
    Record {
        value: T,
    },
    /// A single item.
    Tuple(T),
    Empty,
}
