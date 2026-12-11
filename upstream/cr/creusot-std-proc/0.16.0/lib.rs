use creusot_std::prelude::{
    Ghost, Snapshot, ensures, ghost, ghost_let, proof_assert, requires, snapshot,
};

#[requires(value > 0)]
#[ensures(|result| result > value)]
pub fn report(value: u32) -> u32 {
    value + 1
}

pub fn proof(value: u32) {
    let _: Snapshot<u32> = snapshot!(value);
    let _: Ghost<u32> = ghost!(value);
    ghost_let!(mut _buffer = Vec::<u32>::new());
    proof_assert!(value > 0);
}

#[cfg(feature = "verification")]
#[derive(
    creusot_std_proc::Clone,
    creusot_std_proc::Default,
    creusot_std_proc::PartialEq,
    creusot_std_proc::Eq,
    creusot_std_proc::PartialOrd,
    creusot_std_proc::Ord,
)]
pub struct Record {
    pub value: u32,
}
