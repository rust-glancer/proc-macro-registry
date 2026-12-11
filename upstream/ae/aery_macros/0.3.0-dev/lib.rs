use aery::prelude::{CleanupPolicy, Relation};

#[derive(Relation)]
pub struct Connects;

#[derive(Relation)]
#[aery(Counted, Poly, Symmetric)]
pub struct Joins;
