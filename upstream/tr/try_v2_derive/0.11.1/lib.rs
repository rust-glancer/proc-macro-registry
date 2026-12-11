#![feature(never_type, try_trait_v2, try_trait_v2_residual)]

use try_v2::{IntoIterator, Try};

#[derive(Try, IntoIterator)]
#[must_use]
pub enum Attempt<T, E> {
    Success(T),
    Failed(E),
}

pub fn next(value: Attempt<u32, String>) -> Option<u32> {
    value.into_iter().next()
}

#[derive(Try, try_v2::FromResidual)]
#[FromResidual(Option<Self>)]
#[must_use]
pub enum Choice<T, E> {
    Success(T),
    Failed(E),
}

pub fn option_result(value: Choice<u16, String>) -> Option<Choice<u16, String>> {
    let output = value?;
    Some(Choice::Success(output))
}
