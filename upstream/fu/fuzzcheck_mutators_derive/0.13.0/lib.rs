#![feature(coverage_attribute)]

#[derive(Clone, fuzzcheck::DefaultMutator)]
pub struct Point;

#[derive(Clone, fuzzcheck::DefaultMutator)]
pub enum State {
    Start,
    #[ignore_variant]
    Stop,
}

#[derive(Clone)]
pub struct Empty;

fuzzcheck::make_mutator!(type: pub struct Empty;);
