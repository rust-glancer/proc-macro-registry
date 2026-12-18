use enum_try_as_inner::EnumTryAsInner;

#[derive(EnumTryAsInner)]
pub enum Choice<T> {
    First(T),
    Empty,
}

#[derive(Debug, PartialEq, EnumTryAsInner)]
#[derive_err(Debug, PartialEq)]
pub enum Tagged {
    First(u16),
    Empty,
}

pub fn value(error: TaggedError) -> Option<Tagged> {
    error.into_value()
}

#[derive(Debug, EnumTryAsInner)]
#[derive_err(Debug)]
pub enum Outcome<T = u16> {
    HTTPError { key: T, code: u32 },
    Value(T),
    NotFound,
}

#[test]
fn accessors_distinguish_fields_from_unit_variants() {
    let mut outcome = Outcome::HTTPError {
        key: 2u16,
        code: 404,
    };
    let (_, code) = outcome.try_as_http_error_mut().unwrap();
    *code = 403;
    assert!(outcome.is_http_error());
    let _: (&u16, &u32) = outcome.try_as_http_error().unwrap();
    let _: Result<(u16, u32), OutcomeError> = outcome.try_into_http_error();
    let _: Result<&(), OutcomeError> = Outcome::NotFound.try_as_not_found();
}
