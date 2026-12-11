#![allow(dead_code)]

use getset::{
    CloneGetters, CopyGetters, Getters as BorrowGetters, MutGetters, Setters, WithSetters,
};
use std::sync::Arc;

mod settings {
    use super::*;

    #[derive(BorrowGetters)]
    #[getset(get = "with_prefix pub")]
    pub struct Borrowed<'a, T: 'a, const N: usize = 3> {
        pub bytes: &'a [T; N],
        #[get]
        hidden: T,
        #[getset(skip)]
        skipped: T,
    }

    fn private_override<'a, T, const N: usize>(value: &'a Borrowed<'a, T, N>) -> &'a T {
        value.get_hidden()
    }
}

pub fn public_getter<'a, T, const N: usize>(
    value: &'a settings::Borrowed<'a, T, N>,
) -> &'a &'a [T; N] {
    value.get_bytes()
}

#[derive(CopyGetters, MutGetters, Setters)]
#[getset(get_copy, get_mut = "pub(crate) with_prefix", set)]
struct Edited<T: Copy> {
    r#type: T,
    #[getset(skip)]
    skipped: String,
}

fn edit<T: Copy>(value: &mut Edited<T>, input: T) {
    let _: T = value.r#type();
    let _: &mut T = value.get_type_mut();
    let _: &mut Edited<T> = value.set_type(input);
}

#[derive(CloneGetters, WithSetters)]
struct Shared<T> {
    #[getset(set_with = "pub", get_clone = "pub with_prefix")]
    label: Arc<T>,
    #[getset(set_with)]
    priority: u8,
    anything: String,
}

fn replace<T>(value: Shared<T>, input: Arc<T>) -> Shared<T> {
    let _: Arc<T> = value.get_label();
    value.with_label(input).with_priority(1)
}

#[derive(BorrowGetters, MutGetters, Setters, WithSetters)]
#[getset(get = "pub with_prefix", get_mut, set, set_with)]
struct Unary<T>(T);

fn mutate_unary<T>(mut value: Unary<T>, input: T) -> Unary<T> {
    let _: &T = value.get();
    let _: &mut T = value.get_mut();
    let _: &mut Unary<T> = value.set(input);
    value
}

#[derive(CopyGetters)]
struct CopyUnary(#[get_copy] u16);

#[derive(CloneGetters)]
struct CloneUnary(#[get_clone] String);

fn take_unary(value: Unary<u16>, copy: CopyUnary, clone: CloneUnary) {
    let _: Unary<u16> = value.set_with(copy.get());
    let _: String = clone.get();
}

#[cfg(feature = "check-negative")]
fn rejected(value: &settings::Borrowed<'_, u8>, edited: &mut Edited<u8>, shared: &Shared<u8>) {
    value.get_hidden(); // expected-error E0624
    value.get_skipped(); // expected-error E0599
    edited.set_skipped(String::new()); // expected-error E0599
    shared.get_anything(); // expected-error E0599
}
