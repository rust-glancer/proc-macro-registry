#[shumai::config(path = "bench.toml")]
pub struct Bench {
    name: String,
    threads: Vec<usize>,
    time: usize,
    #[matrix]
    size: u64,
    #[matrix]
    label: Option<String>,
}

pub fn samples(matrix: &BenchMatrix) -> Vec<Bench> {
    matrix.unfold()
}
