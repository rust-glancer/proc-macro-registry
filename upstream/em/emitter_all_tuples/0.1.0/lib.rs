use emitter_all_tuples::all_tuples;

macro_rules! callback {
    () => { pub struct Empty; };
    ($last:ident) => { pub struct $last; };
    ($first:ident, $($rest:ident),+) => { callback!($($rest),+); };
}

all_tuples!(callback, 16, P);

pub fn generated_type() -> P14 {
    P14
}
