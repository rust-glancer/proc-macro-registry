const SIZES: &[usize] = &[1, 2, 3];
const SAMPLE_COUNT: u32 = 10;

#[harness::bench(crate = ::harness, types = [u8, u16], consts = SIZES)]
fn generic<T: Default, const N: usize>() {
    harness::black_box((T::default(), N));
}

fn sizes() -> [usize; 2] {
    [1, 3]
}

#[harness::bench(crate = ::harness, args = sizes(), bytes_count = 4usize, sample_count = SAMPLE_COUNT)]
fn input(value: usize) {
    harness::black_box(value);
}

#[harness::bench_group(crate = ::harness, sample_size = SAMPLE_COUNT, skip_ext_time)]
mod group {
    #[harness::bench(crate = ::harness)]
    fn small() {
        harness::black_box(3u8);
    }
}
