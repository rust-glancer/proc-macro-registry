#[derive(linearize::Linearize)]
pub enum Setting {
    Fast = 8,
    Slow = 3,
}

#[derive(linearize::Linearize)]
pub struct Bits {
    pub first: bool,
    pub last: Option<bool>,
}

#[derive(linearize::Linearize)]
pub struct Only;

#[derive(linearize::Linearize)]
pub struct Pair(bool, Option<bool>);

pub const PAIR_LENGTH: usize = <Pair as linearize::Linearize>::LENGTH;
