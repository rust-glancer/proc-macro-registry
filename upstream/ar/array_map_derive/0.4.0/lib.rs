use array_map::{Indexable, ReverseIndexable};

#[derive(Indexable)]
pub enum Mode {
    Fast = 3,
    #[index(disabled)]
    Internal = 9,
    Slow = 2,
}

pub fn variants() -> (usize, Mode, Option<Mode>) {
    let last = Mode::iter().next_back();
    (Mode::Fast.index(), Mode::from_index(1), last)
}
