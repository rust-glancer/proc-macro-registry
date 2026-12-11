use cvlr::{cvlr_assert_all, cvlr_assume_that, cvlr_eval_all, mock_fn, rule};

pub fn implementation(value: u32) -> u32 {
    value
}

#[mock_fn(with = crate::implementation, when = "verify")]
pub fn model(value: u32) -> u32 {
    value.saturating_add(1)
}

#[rule]
pub fn model_ordering_rule() {
    let input = 4u32;
    cvlr_assume_that!(input <= 10);
    cvlr_assert_all!(model(input) >= input, cvlr_eval_all!(input > 0, input != 8));
}
