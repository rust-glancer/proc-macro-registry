use spec::spec;

#[spec(name = "identity", shall = "return the provided value", cert {
    assert_eq!(identity(3), 3);
})]
pub fn identity(value: u8) -> u8 {
    value
}

#[spec(name = "result", cond = "is ready, it contains a value")]
pub enum State {
    Ready(u8),
    Pending,
}
