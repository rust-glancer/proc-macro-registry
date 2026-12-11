use quantities::prelude::*;

#[quantity]
#[ref_unit(Item, "it")]
pub struct Count;

pub fn count(amount: AmountT) -> Count {
    Count::new(amount, CountUnit::Item)
}
