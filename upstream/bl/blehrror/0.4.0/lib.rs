#[blehrror::make_error(module = crate)]
pub struct Failure {
    pub message: String,
    pub context: Vec<String>,
}

pub fn parse(input: &str) -> Result<u32, Failure> {
    input
        .parse()
        .with_err_msg("failed to parse number")
        .with_context("reading input")
}
