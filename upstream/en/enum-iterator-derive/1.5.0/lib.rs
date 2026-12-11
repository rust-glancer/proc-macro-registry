#![allow(dead_code)]

use enum_iterator as sequence;
use enum_iterator::Sequence as Walk;

#[derive(Walk)]
enum Choice {
    Unit,
    Flag(bool),
    Both(bool, bool),
}

#[derive(Walk)]
#[enum_iterator(crate = crate::sequence)]
struct Pair<A, B>(A, B);

fn check() {
    let _: usize = Choice::CARDINALITY;
    let _: Option<Choice> = Choice::first();
    let _: Option<Choice> = Choice::Both(true, false).previous();
    let _: Option<Pair<bool, Choice>> = Pair::last();
}
