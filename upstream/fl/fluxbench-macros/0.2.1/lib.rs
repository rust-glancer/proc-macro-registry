use fluxbench::{Bencher, bench, chart, compare, group, report, synthetic, verify};

#[bench(group = "scan", budget = "100ms")]
pub fn scan(b: &mut Bencher) {
    b.iter(|| std::hint::black_box(1u64));
}

const SMALL: usize = 4;
const LARGE: usize = 8;

#[bench(args = [SMALL, LARGE], sample_count = 10)]
pub fn parameterized(b: &mut Bencher, n: usize) {
    b.iter(|| std::hint::black_box(n));
}

#[group(id = "scan", sample_count = 10)]
pub struct ScanGroup;

#[verify(expr = "scan < 1000", margin = 5)]
pub struct ScanTime;

#[synthetic(formula = "scan - setup", unit = "ns")]
pub struct ScanMetric;

#[report(title = "Scan benchmarks", layout = "2x2")]
pub struct Dashboard;

#[chart(benchmarks = ["scan"], target = 50, row = 1, col = 2)]
pub struct Chart;

#[compare(benchmarks = ["scan", "parse"], baseline = "parse")]
pub struct Compare;
