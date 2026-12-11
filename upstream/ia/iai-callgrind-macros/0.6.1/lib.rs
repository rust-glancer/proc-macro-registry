use iai_callgrind::{Command, LibraryBenchmarkConfig, binary_benchmark, library_benchmark};
use iai_callgrind_macros::IntoInner;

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
    count::wrapper();
    let _ = measure::simple();
}

#[derive(IntoInner)]
struct Wrapped(String);

pub fn to_string(value: &str) -> String {
    String::from(&Wrapped(value.into()))
}

const _: fn() -> Option<iai_callgrind::__internal::InternalBinaryBenchmarkConfig> =
    measure::__get_config;
