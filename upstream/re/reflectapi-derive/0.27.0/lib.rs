use reflectapi::{Input, Output, ResponseError};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Input)]
pub struct Request<T> {
    pub value: T,
    #[reflectapi(input_skip)]
    pub internal: String,
}

#[derive(Serialize, Output)]
pub struct Reply {
    pub value: u64,
}

#[derive(Serialize, Output, ResponseError)]
pub enum ChildError {
    #[reflectapi(status = 409)]
    Duplicate,
}

#[derive(Serialize, Output, ResponseError)]
pub enum Error {
    #[reflectapi(status = 404)]
    Missing(String),
    #[reflectapi(transparent)]
    Child(ChildError),
}

pub fn check(error: Error) -> u16 {
    error.status().as_u16()
}
