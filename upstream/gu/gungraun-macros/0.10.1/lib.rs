use gungraun::{Command, LibraryBenchmarkConfig, binary_benchmark, library_benchmark};
use gungraun_macros::IntoInner;

fn bench_config() -> LibraryBenchmarkConfig {
    LibraryBenchmarkConfig::default()
}

#[library_benchmark(config = bench_config())]
fn count() -> u64 {
    42
}

#[binary_benchmark]
#[bench::simple("status")]
fn measure(arg: &str) -> Command {
    let mut command = Command::new("echo");
    command.arg(arg);
    command
}

pub fn check_wrappers() {
    let _ = count::__BENCHES;
    let _ = measure::simple();
}

#[derive(IntoInner)]
struct Wrapped(String);

pub fn to_string(value: &str) -> String {
    String::from(&Wrapped(value.into()))
}
