#[doc_for::doc_impl]
pub struct Status {
    /// Display name.
    pub name: u8,
}

#[derive(doc_for::DocDyn, doc_for::DocFor)]
pub enum Mode {
    /// Active.
    Active,
    Pending,
}
