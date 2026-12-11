use completeness::{Completeness, completable};

#[completable]
pub struct Entry<C: Completeness> {
    pub id: C::Field<u32>,
    pub label: String,
}
