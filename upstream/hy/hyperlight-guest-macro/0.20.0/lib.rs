#![no_std]

use hyperlight_common::flatbuffer_wrappers::function_call::FunctionCall;
use hyperlight_common::flatbuffer_wrappers::function_types::ReturnValue;
use hyperlight_guest::error::HyperlightGuestError;
use hyperlight_guest_bin::{dispatch, guest_function, host_function, main};

#[main]
fn initialize() {}

#[guest_function("AddOne")]
fn add_one(value: i32) -> i32 {
    value + 1
}

#[host_function("GetWeekday")]
pub fn weekday(date: i64) -> Result<i32, HyperlightGuestError>;

#[dispatch]
fn route(_call: FunctionCall) -> Result<ReturnValue, HyperlightGuestError> {
    Ok(ReturnValue::Int(0))
}
