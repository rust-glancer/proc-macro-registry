use merge::Merge;

#[derive(Merge)]
#[merge(strategy = merge::bool::overwrite_false)]
pub struct Options {
    fallback: bool,
    #[merge(strategy = merge::vec::append)]
    values: Vec<u32>,
    #[merge(skip)]
    untouched: u32,
}

#[derive(Merge)]
pub struct Empty;

pub fn check(options: &mut Options, other: Options) {
    options.merge(other);
}

fn overwrite<T>(current: &mut T, other: T) {
    *current = other;
}

#[derive(merge::Merge)]
#[merge(strategy = overwrite)]
pub struct Pair(#[merge(skip)] pub bool, pub u8);

pub fn take_next(mut pair: Pair, other: Pair) -> Pair {
    merge::Merge::merge(&mut pair, other);
    pair
}
