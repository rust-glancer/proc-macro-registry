use derive_stable_id::StableId;
use stable_id_traits::{CastUsize, Inner, Predecessor, Successor};

#[derive(StableId)]
pub struct RowId(u32);

pub fn second() -> u32 {
    RowId::cast_from(1).next_value().project()
}
