use qbice_stable_hash::StableHash;

#[derive(StableHash)]
#[stable_hash_crate(qbice_stable_hash)]
pub struct Record<T>(pub T)
where
    T: Clone;

#[derive(StableHash)]
#[stable_hash_crate(qbice_stable_hash)]
pub enum Outcome {
    Done,
    Missing,
}
