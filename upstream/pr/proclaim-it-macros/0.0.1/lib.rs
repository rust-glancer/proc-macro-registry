use proclaim_it::{assert_that, spec};

#[spec]
fn examples() {
    let actual = 42;
    let result: Result<u32, ()> = Ok(actual);
    assert_that! { actual == 42 }
    assert_that! { result is Ok }
}
