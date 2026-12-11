use derive_partial_eq_extras::PartialEqExtras;

pub struct Uncomparable;

#[derive(PartialEqExtras)]
pub struct Record {
    pub count: u32,
    #[partial_eq_ignore]
    pub cache: Uncomparable,
}

#[derive(PartialEqExtras)]
pub enum Choice {
    Unit,
    Data {
        count: u32,
        #[partial_eq_ignore]
        cache: Uncomparable,
    },
}

pub fn compare(left: &Record, right: &Record) -> bool {
    left == right
}
