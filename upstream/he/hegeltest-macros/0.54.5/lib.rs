use hegel::{DefaultGenerator, TestCase, generators};

#[derive(DefaultGenerator)]
pub struct Input {
    count: u32,
}

#[hegel::test(test_cases = 2)]
fn check(tc: TestCase) {
    let input = tc.draw(generators::from_type::<Input>());
    let _ = input.count;
}

#[hegel::standalone_function]
pub fn exercise(tc: TestCase, count: u32) {
    let sample: u32 = tc.draw(generators::integers());
    let _ = (sample, count);
}

pub fn named_draw() -> impl Fn(TestCase) {
    hegel::rewrite_draws!(|tc: TestCase| {
        let _sample: u32 = tc.draw(generators::integers());
    })
}

#[derive(DefaultGenerator)]
pub struct Coordinate(pub i32);
