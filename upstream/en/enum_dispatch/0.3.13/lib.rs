#![allow(dead_code)]

use enum_dispatch::enum_dispatch as dispatch;

#[dispatch]
trait Evaluate {
    fn evaluate(&self) -> i32;
}

struct Plain(i32);
struct Special(i32);

impl Evaluate for Plain {
    fn evaluate(&self) -> i32 {
        self.0
    }
}

impl Evaluate for Special {
    fn evaluate(&self) -> i32 {
        self.0
    }
}

#[dispatch(Evaluate)]
enum Choice {
    Plain,
    Named(Special),
}

fn check() {
    let cases = [Choice::Plain(Plain(1)), Choice::Named(Special(2))];
    let _: i32 = cases[0].evaluate();
}

struct Holder<T>(T);

#[dispatch]
enum GenericChoice<T> {
    Plain,
    Named(Holder<T>),
}

fn rewritten_generic() {
    let _: GenericChoice<u32> = GenericChoice::Plain(Plain(1));
    let _ = GenericChoice::Named(Holder(2u32));
}

#[dispatch]
enum Dispatch<'a, T: Clone = u16, const N: usize = 4>
where
    T: 'a,
{
    Plain,
    Borrowed(&'a [T; N]),
}

fn generic_defaults() -> Dispatch<'static> {
    Dispatch::Plain(Plain(1))
}

#[dispatch(GenericChoice<T>)]
trait Describe<T> {
    fn describe(&self, value: T) -> T {
        value
    }
}

impl<T> Describe<T> for Holder<T> {}
impl<T> Describe<T> for Plain {}
