use prusto::types::{Presto, PrestoTy};

#[derive(prusto::Presto)]
pub struct Entry {
    pub name: String,
    pub count: i64,
}

#[derive(prusto::Presto)]
pub struct Counter {
    pub count: i64,
}

pub fn schema() -> PrestoTy {
    Entry::ty()
}

pub fn counter_value(counter: &Counter) -> <Counter as Presto>::ValueType<'_> {
    counter.value()
}
