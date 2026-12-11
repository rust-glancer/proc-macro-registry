#![allow(dead_code)]

use auto_enums::{auto_enum, enum_derive};

#[enum_derive(Debug, Display)]
enum Either<Text, Number> {
    Text(Text),
    Number(Number),
}

#[enum_derive(DoubleEndedIterator, ExactSizeIterator, FusedIterator)]
enum Iter<Left, Right> {
    Left(Left),
    Right(Right),
}

#[auto_enum(Iterator)]
fn values(single: bool) -> impl Iterator<Item = i32> {
    if single { core::iter::once(5) } else { 4..10 }
}

fn check() {
    let _: String = Either::<&str, i32>::Text("value").to_string();
    let mut iter = Iter::<core::iter::Once<i32>, _>::Right(1..4);
    let _: usize = iter.len();
    let _: Option<i32> = iter.next_back();
    let _: Vec<i32> = values(false).collect();
}
