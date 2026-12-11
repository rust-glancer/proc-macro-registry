#![cfg_attr(all(test, feature = "nightly"), feature(test))]

#[cfg(test)]
mod tests {
    #[test_generator::test_resources("resources/*.txt")]
    fn checks(path: &str) {
        assert!(path.ends_with(".txt"));
    }
}

#[cfg(all(test, feature = "nightly"))]
mod benches {
    extern crate test;

    #[test_generator::bench_resources("resources/*.txt")]
    fn per_resource(bencher: &mut test::Bencher, path: &str) {
        bencher.iter(|| std::hint::black_box(path.len()));
    }
}
