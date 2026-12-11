pub trait Range {
    fn pattern(self, pattern: impl ToString) -> Self;
    fn range(self, property: impl ToString, min: impl ToString, max: impl ToString) -> Self;
}

#[derive(range_derive::Range)]
pub struct Query {
    pub limit: u32,
}
