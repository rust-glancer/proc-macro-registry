use xrpl::models::{Amount, Currency, Model, ValidateCurrencies};

pub mod models {
    pub use xrpl::models::XRPLModelResult;
}

#[derive(xrpl_rust_macros::ValidateCurrencies)]
pub struct Payment<'a> {
    pub amount: Amount<'a>,
    pub fee: Option<xrpl::models::XRPAmount<'a>>,
    pub currency: Option<Currency<'a>>,
    pub memo: String,
}

pub fn validate(payment: &Payment<'_>) -> models::XRPLModelResult<()> {
    payment.validate_currencies()
}
