use std::future::Future;

use wasm_bindgen_test::{wasm_bindgen_bench as wasm_bench, Criterion};

mod runtime {
    pub use wasm_bindgen_test as harness;
}

#[wasm_bindgen_test::wasm_bindgen_test]
pub fn wasm_case() -> Result<(), &'static str> {
    Ok(())
}

#[wasm_bindgen_test::wasm_bindgen_test(unsupported = test, crate = crate::runtime::harness)]
#[ignore = "requires the test runner"]
#[should_panic(expected = "example failure")]
fn fallback_case() {
    panic!("example failure");
}

#[wasm_bindgen_test::wasm_bindgen_test(async)]
pub fn async_case() -> impl Future<Output = ()> {
    std::future::ready(())
}

#[wasm_bench(async, crate = crate::runtime::harness)]
#[ignore]
pub fn bench_case(criterion: &mut Criterion) -> impl Future<Output = ()> + '_ {
    async move {
        std::hint::black_box(criterion);
    }
}

pub fn written_signatures_are_callable(criterion: &mut Criterion) {
    let _: Result<(), &'static str> = wasm_case();
    drop(async_case());
    drop(bench_case(criterion));
}
