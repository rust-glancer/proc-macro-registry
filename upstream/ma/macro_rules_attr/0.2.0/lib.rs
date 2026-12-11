use macro_rules_attr::{apply, extend};

macro_rules! rename_unit {
    ($vis:vis struct $source:ident; => $name:ident) => { $vis struct $name; };
}

macro_rules! implement_count {
    ($vis:vis struct $name:ident; ($count:literal)) => {
        impl $name {
            pub const COUNT: usize = $count;
        }
    };
}

#[apply(rename_unit => Renamed)]
pub struct Original;

#[extend(implement_count(42))]
pub struct Counted;

pub const COUNT: usize = Counted::COUNT;
