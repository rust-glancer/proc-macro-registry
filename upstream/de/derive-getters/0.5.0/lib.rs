#![allow(dead_code)]

use derive_getters::{Dissolve, Getters as DeriveGetters};

#[derive(DeriveGetters, Dissolve)]
struct Input<'a, T> {
    text: String,
    part: &'a T,
    #[getter(copy)]
    bits: u16,
    #[getter(skip)]
    hidden: T,
}

#[derive(Dissolve)]
struct Wrap(String);

fn accessor<'a, T>(record: &'a Input<'a, T>) {
    let _: &String = record.text();
    let _: &'a T = record.part();
    let _: u16 = record.bits();
}

fn destructure<T>(record: Input<'_, T>, wrapped: Wrap) {
    let _: (String, &T, u16, T) = record.dissolve();
    let _: String = wrapped.dissolve();
}

#[derive(Dissolve)]
#[dissolve(rename = "into_parts")]
struct Pair(u8, String);

#[derive(Dissolve)]
#[dissolve(rename = "into_inner")]
struct Payload {
    text: String,
}

fn renamed(pair: Pair, payload: Payload) {
    let _: (u8, String) = pair.into_parts();
    let _: String = payload.into_inner();
}

#[derive(DeriveGetters, Dissolve)]
#[dissolve(rename = "split")]
pub struct Record<'a, T>
where
    T: Clone,
{
    #[getter(rename = "label")]
    text: String,
    #[getter(rename = "source")]
    part: &'a T,
}

pub fn rename(record: Record<'_, u32>) {
    let _: &String = record.label();
    let parts = record.split();
    let _: (String, &u32) = parts;
}
