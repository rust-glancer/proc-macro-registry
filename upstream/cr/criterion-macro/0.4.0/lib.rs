#![feature(custom_test_frameworks)]
#![test_runner(criterion::runner)]

#[cfg(test)]
fn bench_config() -> criterion::Criterion {
    criterion::Criterion::default().sample_size(50)
}

#[cfg(test)]
#[criterion_macro::criterion(bench_config())]
fn parse(c: &mut criterion::Criterion) {
    c.bench_function("parse", |b| b.iter(|| "123".parse::<u32>()));
}
