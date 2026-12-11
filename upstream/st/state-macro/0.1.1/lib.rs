use state_macro::{stateful, stateful_cloned, stateful_expr, with_state};

#[derive(Clone)]
pub struct Store(pub i32);

fn apply(state: Store, amount: i32) -> i32 {
    state.0 + amount
}

#[stateful(Store)]
pub fn total(amount: i32) -> i32 {
    ::apply(amount)
}

#[stateful_cloned(Store)]
pub fn cloned_total(amount: i32) -> i32 {
    ::apply(amount)
}

#[stateful_expr(Store, state.clone())]
pub fn configured_total(amount: i32) -> i32 {
    ::apply(amount)
}

pub fn call(state: Store) -> i32 {
    with_state!(state; ::apply(10))
}
