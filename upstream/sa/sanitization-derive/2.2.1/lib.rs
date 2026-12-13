#![allow(dead_code)]

use sanitization as secure;

#[derive(sanitization::SecureSanitize)]
pub struct Record<T> {
    value: T,
    #[sanitization(skip, reason = "public metadata")]
    counter: u32,
}

#[derive(sanitization::SecureSanitize, sanitization::SecureSanitizeOnDrop)]
pub struct ClearOnDrop([u8; 16]);

#[derive(Clone, Copy, sanitization::ConstantTimeEq, sanitization::ConditionallySelectable)]
pub struct ChoiceRecord(u32);

#[derive(sanitization::SecureSanitize)]
#[sanitization(crate = "secure")]
pub struct Alternate(u32);
