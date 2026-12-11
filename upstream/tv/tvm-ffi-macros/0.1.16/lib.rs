pub fn classify(value: tvm_ffi::Any) -> f64 {
    tvm_ffi::match_any!(value {
        i64(number) if number > 0 => number as f64,
        f64(number) => number,
        _ => 0.0,
    })
}
