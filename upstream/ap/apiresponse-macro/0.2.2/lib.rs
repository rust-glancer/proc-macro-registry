#[derive(apiresponse::Response)]
pub enum Failure {
    #[response(code = 1001, status = 404)]
    Missing,
    #[response(code = 1002)]
    Invalid(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("request failed")
    }
}
