pub extern crate expect_json;
extern crate self as axum_test;

use expect_json::expect_core::ExpectOp;

#[derive(Debug)]
#[expect_json::expect_core::expect_op(name = "ready")]
pub struct IsReady;

impl ExpectOp for IsReady {}

mod axum_path {
    #[derive(Debug)]
    #[expect_json_macros::expect_op_for_axum_test(name = "ready")]
    pub struct IsReadyForAxum;

    impl expect_json::expect_core::ExpectOp for IsReadyForAxum {}
}

pub fn check_value() -> serde_json::Value {
    IsReady.into()
}

pub fn check_axum_value() -> serde_json::Value {
    axum_path::IsReadyForAxum.into()
}
