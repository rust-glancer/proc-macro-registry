use qa_macros::traces;

#[test]
#[traces(REQ_VALID_STATUS, REQ_EMPTY_INPUT)]
fn when_empty() {}
