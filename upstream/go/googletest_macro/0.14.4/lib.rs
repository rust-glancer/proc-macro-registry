use googletest::prelude::*;

#[derive(MatcherBase)]
pub struct Check;

#[derive(MatcherBase)]
pub struct Expected<'a, T: Clone = u8>(pub &'a T)
where
    T: Send;

pub fn require_matcher_base(value: &u8) -> impl MatcherBase + '_ {
    Expected(value)
}

#[googletest::gtest]
fn reports_unit_outcome() {
    expect_that!(1, eq(1));
}

#[googletest::test]
fn reports_unit_outcome_via_alias() {
    expect_that!(2, eq(2));
}
