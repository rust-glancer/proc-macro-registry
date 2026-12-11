use pleme_allvariants_derive::AllVariants;

#[derive(AllVariants)]
pub enum Mode {
    Fast,
    Slow,
}

pub const MODES: &[Mode] = Mode::all();
