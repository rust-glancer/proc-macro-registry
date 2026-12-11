#![allow(dead_code)]

use derive_quickcheck_arbitrary::Arbitrary;

fn pick(_: &mut quickcheck::Gen) -> u32 {
    1
}

#[derive(Clone, Arbitrary)]
struct Trial {
    #[arbitrary(gen(pick))]
    value: u32,
    #[arbitrary(default)]
    id: String,
}

#[derive(Clone, Arbitrary)]
#[arbitrary(where(T: Default + Clone + 'static))]
struct Sample<T> {
    #[arbitrary(default)]
    value: T,
}
