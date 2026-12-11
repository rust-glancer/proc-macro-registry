#[prusti_contracts::requires(value > 0)]
pub fn positive(value: u32) -> u32 {
    let start = value;
    let limit = 1;
    prusti_contracts::body_invariant!(limit > start);
    prusti_contracts::body_variant!(limit);
    prusti_contracts::prusti_assert!(limit > start);
    prusti_contracts::prusti_assume!(limit > start);
    prusti_contracts::prusti_refute!(limit < start);
    value
}
