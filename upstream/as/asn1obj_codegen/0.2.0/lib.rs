use asn1obj::asn1impl::{Asn1Op, Asn1Selector};
use asn1obj::base::{Asn1Integer, Asn1Null, Asn1Object};
use asn1obj::{asn1obj_error_class, asn1obj_new_error};
use asn1obj_codegen::{asn1_choice, asn1_int_choice, asn1_obj_selector, asn1_sequence};
use std::{error::Error, io::Write};

#[asn1_sequence()]
pub struct Pair {
    pub left: Asn1Integer,
    pub right: Asn1Integer,
}

#[asn1_obj_selector(prime = "1.2.840.10045.1.1", char_two = "1.2.840.10045.1.2")]
pub struct Field {
    pub val: Asn1Object,
}

#[asn1_choice(selector = kind)]
pub struct FieldValue {
    pub kind: Field,
    pub prime: Asn1Integer,
    pub char_two: Asn1Null,
}

#[asn1_int_choice(selector = kind, small = 0, empty = 1)]
pub struct Value {
    pub kind: i32,
    pub small: Asn1Integer,
    pub empty: Asn1Null,
}

pub fn new_pair() -> Pair {
    Pair::init_asn1()
}
pub fn field_kind(field: &Field) -> Result<String, Box<dyn Error>> {
    field.encode_select()
}
