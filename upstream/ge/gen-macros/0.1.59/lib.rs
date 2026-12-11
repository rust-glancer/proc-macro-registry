pub trait BackendError {
    fn is_retryable(&self) -> bool;
    fn is_auth_failure(&self) -> bool;
    fn kind(&self) -> &'static str;
}

pub trait OutcomeLattice {
    fn severity(&self) -> u32;
    fn baseline() -> Self;
}

#[derive(gen_platform::Discriminant, gen_platform::BackendError)]
pub enum Problem {
    #[discriminant(name = "retry")]
    #[backend_error(transient)]
    Retry(String),
    #[backend_error(auth)]
    Login { reason: String },
}

#[derive(gen_platform::OutcomeLattice)]
pub enum ResultKind {
    #[outcome(baseline)]
    Ready,
    #[outcome(severity = 5)]
    Blocked { reason: String },
}

#[derive(gen_platform::FromStrKind)]
pub enum BuildState {
    #[from_str_kind(name = "pending")]
    Pending,
}

#[derive(gen_platform::TypedDispatcher)]
pub enum Command {
    Stop,
    Start { port: u16 },
}
