#[derive(Debug, error_stack_derive::ErrorStack)]
#[error_message("missing")]
pub struct Missing;

#[derive(Debug, error_stack_derive::ErrorStack)]
pub enum State {
    Broken,
}
