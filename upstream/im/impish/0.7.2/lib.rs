#[impish::contract("normalise/A1")]
fn lowercases_ascii() {
    assert_eq!("RUST".to_ascii_lowercase(), "rust");
}
