#[wasm_lite::export]
pub fn increment(value: i32) -> i32 {
    value + 1
}

wasm_lite::import! {
    "Math" {
        fn sign(value: f64) -> f64;
        fn absolute(value: f64) -> f64 as "abs";
    }
}

wasm_lite::js_class! {
    type Counter;
    impl Counter {
        fn value(&self) -> i32;
        fn add(&self, amount: i32) -> i32 as "increase";
    }
}

#[cfg(test)]
mod tests {
    #[wasm_lite::wasm_lite_test]
    fn adds() {
        assert_eq!(2 + 2, 4);
    }
}

#[wasm_lite::wasm_lite_bench]
fn count(bencher: &mut wasm_lite::Bencher) {
    bencher.iter(|| 2 + 2);
}
