use alien_error::AlienErrorData;

#[derive(Debug, AlienErrorData)]
pub enum Failure {
    #[error(
        code = "NOT_FOUND",
        retryable = "false",
        internal = "false",
        http_status_code = 404,
        message = "missing {key}",
        hint = "try {key}"
    )]
    Missing { key: String },
    #[error(
        retryable = "inherit",
        internal = "inherit",
        http_status_code = "inherit",
        human = "transparent"
    )]
    Outer,
}

pub fn report(error: &Failure) -> (String, Option<serde_json::Value>) {
    (error.to_string(), error.context())
}
