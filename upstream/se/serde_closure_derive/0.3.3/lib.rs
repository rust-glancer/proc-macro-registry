use serde_closure::{desugar, traits, Fn as Wrap, FnMut as WrapMut, FnOnce as WrapOnce};

#[desugar]
pub fn apply<F: traits::Fn(u64) -> u64>(callback: F) -> u64 {
    callback.call((3,))
}

#[desugar]
pub fn apply_borrowed<F: traits::Fn(&u64) -> u64>(callback: F, input: &u64) -> u64 {
    callback.call((input,))
}

pub fn exercise() {
    let offset = 8_u64;
    let callback = Wrap!(move |value: u64| value + offset);
    assert_eq!(apply(callback), 11);

    let mut sum = 0_u64;
    let mut callback = WrapMut!(move |value: u64| {
        sum += value;
        sum
    });
    assert_eq!(traits::FnMut::call_mut(&mut callback, (5,)), 5);
    assert_eq!(traits::FnMut::call_mut(&mut callback, (7,)), 12);

    let callback = WrapOnce!(move |value: u64| offset + value);
    assert_eq!(traits::FnOnce::call_once(callback, (4,)), 12);
    assert_eq!(apply_borrowed(|value: &u64| *value + 1, &6), 7);
}
