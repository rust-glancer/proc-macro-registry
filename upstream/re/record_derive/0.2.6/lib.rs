use blockify::record::Record;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Record)]
pub struct Detail {
    value: String,
}

pub fn hash(detail: &Detail) -> blockify::Hash {
    detail.hash()
}
