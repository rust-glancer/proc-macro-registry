use qsync::qsync;

#[qsync]
pub struct Query {
    pub value: String,
}

#[qsync(group = sample)]
pub async fn run() -> usize {
    1
}
