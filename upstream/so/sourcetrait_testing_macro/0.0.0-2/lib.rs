#![cfg_attr(test, feature(test))]
#![cfg(test)]

extern crate test;

use sourcetrait_testing::prelude::{benched, named, tested};

#[tested]
fn ordinary() {
    assert_eq!(function_name!(), "ordinary");
}

#[tested(tokio(flavor = "current_thread"))]
async fn asynchronous() {}

#[benched]
fn sample(bencher: &mut test::Bencher) {
    bencher.iter(|| 2 + 2);
}

#[tested(tokio(flavor = "current_thread", unstable))]
async fn asynchronous_unstable() {}
