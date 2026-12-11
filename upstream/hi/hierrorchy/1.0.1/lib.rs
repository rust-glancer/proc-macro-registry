use hierrorchy::{error_leaf, error_node};
use std::error::Error;

#[error_leaf(message = format!("missing {}", self.field))]
pub struct Missing {
    pub field: &'static str,
}

error_node! {
    pub type Failure<std::io::Error, Missing> = "failed to load data"
}

pub fn missing(field: &'static str) -> Failure {
    Missing { field }.into()
}
