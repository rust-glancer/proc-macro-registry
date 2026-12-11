#[oxid_export::module]
pub mod metrics {
    pub fn scale(x: f64) -> f64 {
        x * 2.0
    }

    pub fn count() -> i64 {
        1
    }
}

pub fn declared_wasm_exports() -> [extern "C" fn(*const u8, u32); 2] {
    [
        __oxid_wasm_metrics::__oxid_metrics_f_scale,
        __oxid_wasm_metrics::__oxid_metrics_f_count,
    ]
}
