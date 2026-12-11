#[cfg(target_os = "emscripten")]
pub mod web {
    use emscripten_rs_sys::em_asm::*;
    use emscripten_rs_sys::em_js::{inline_js, js};

    js! {
        fn report(value: i32) { console.log(value); }
        fn number(value: i32) -> i32 { return value; }
    }

    pub fn compute(value: i32) -> (i32, f64) {
        let a: i32 = inline_js!((value: i32) -> i32 { return value + 1; });
        let b: f64 = js_asm!(|value| -> f64 {
            return value + 0.5;
        });
        (a, b)
    }
}
