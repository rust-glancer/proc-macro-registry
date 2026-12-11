#[derive(kittycad_unit_conversion_derive::UnitConversion)]
pub enum AngleUnit {
    Radians,
}

pub fn convert(input: f64) -> f64 {
    AngleUnit::Radians.convert_to(AngleUnit::Radians, input)
}
