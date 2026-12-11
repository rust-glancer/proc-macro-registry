#[global_allocator]
static ALLOCATOR: checkers::Allocator = checkers::Allocator::system();

#[cfg(test)]
fn verify_sample(state: &mut checkers::State) {
    let mut violations = Vec::new();
    state.validate(&mut violations);
    assert!(violations.is_empty());
}

#[checkers::test(capacity = 2048, verify = "verify_sample")]
fn sample() {
    drop(Box::new(42));
}
