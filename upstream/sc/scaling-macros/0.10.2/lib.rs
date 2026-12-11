#[scaling::bench]
fn nothing() {}

#[scaling::bench_scaling(nmin = 1)]
fn sum(n: usize) -> usize {
    (0..n).sum()
}

#[scaling::input(group = "sorting")]
fn values() -> Vec<u64> {
    vec![2, 1]
}

#[scaling::bench(group = "sorting")]
fn sort(values: &mut Vec<u64>) -> u64 {
    values.sort();
    values[0]
}

#[scaling::metrics(group = "sorting")]
fn metrics(_output: u64) -> scaling::Metrics {
    scaling::Metrics::new()
}
