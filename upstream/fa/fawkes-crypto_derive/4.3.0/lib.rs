use fawkes_crypto::{
    circuit::{
        bool::CBool,
        cs::{CS, RCS},
        num::CNum,
    },
    core::signal::Signal,
    native::ecc::EdwardsPoint,
};

#[derive(Clone, fawkes_crypto_derive::Signal)]
#[Value = "EdwardsPoint<C::Fr>"]
pub struct CircuitPoint<C: CS> {
    pub x: CNum<C>,
    pub y: CNum<C>,
}
