#[derive(Clone, clone_with::CloneWith)]
pub struct Pair {
    pub first: Option<String>,
    pub last: u64,
}
