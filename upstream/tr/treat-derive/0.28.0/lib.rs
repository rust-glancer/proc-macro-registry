#[derive(Debug, Clone, Copy, treat::rpc::WireEnum)]
pub enum Failure {
    #[code("invalid")]
    Invalid,
    #[undeclared]
    Other,
}
