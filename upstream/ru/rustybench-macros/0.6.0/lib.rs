#[rustybench::bench_group(name = "math")]
pub mod math {
    #[rustybench::bench]
    pub fn plain() -> u32 {
        4
    }

    #[rustybench::bench(args = [1, 2])]
    pub fn with_input(value: u32) -> u32 {
        value * 2
    }

    #[rustybench::bench(types = [u32, u64])]
    pub fn generic<T: Default>() -> T {
        T::default()
    }
}
