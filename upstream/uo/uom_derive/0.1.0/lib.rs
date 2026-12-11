pub trait Uom {
    fn uom() -> String;
}

#[derive(uom_derive::Uom)]
pub struct Meter;

#[derive(uom_derive::Uom)]
#[uom(label = "centimetre")]
pub struct Centimeter;

pub fn labels() -> (String, String) {
    (Meter::uom(), Centimeter::uom())
}
