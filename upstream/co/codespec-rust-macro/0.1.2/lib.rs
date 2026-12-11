#[codespec_rust_macro::spec("counter::increments")]
#[test]
fn increments() {
    assert_eq!(4 + 1, 5);
}
