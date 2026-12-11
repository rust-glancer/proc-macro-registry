use lender::prelude::*;

pub fn selected(values: &[u8]) -> Vec<u8> {
    let mut selected = Vec::new();
    lender::for_!(value @ (1 | 2) in values.iter().copied().into_into_lender() {
        selected.push(value);
    });
    selected
}
