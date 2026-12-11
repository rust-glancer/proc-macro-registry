use assertr::matchers::eq;
use assertr::prelude::*;

struct User {
    name: &'static str,
}

pub fn check_user() {
    let user = User { name: "Alice" };
    assert_that!(user).matches(assertr::partial!(User {
        name: eq("Alice"),
        ..
    }));
}

#[assertr::fluent_expressions]
pub fn check_number() {
    let number = 4;
    number.must().be_greater_than(2).be_less_than(6);
}

#[assertr::fluent_expressions]
pub fn check_owned() {
    let number = 4;
    number.must_owned().be_equal_to(4);
}
