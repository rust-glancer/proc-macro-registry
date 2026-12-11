use structdiff::{Difference, StructDiff};

#[derive(Difference, Clone, Debug, PartialEq)]
#[difference(expose)]
pub struct State {
    pub counter: u32,
    #[difference(skip)]
    pub cache: String,
}

pub fn changes(before: &State, after: &State) -> Vec<StateStructDiffEnum> {
    before.diff(after)
}
