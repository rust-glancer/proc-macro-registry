use unimock::{matching, unimock, MockFn, Unimock};

#[unimock(api = LookupMock)]
pub trait Lookup {
    fn find(&self, port: u16, count: usize) -> String;
}

pub fn mock_lookup() -> Unimock {
    let clause = LookupMock::find
        .each_call(matching!((port, count) if *port == 443 && *count > 1))
        .returns(String::from("found"));
    Unimock::new(clause)
}
