use typeunion::type_union;

type Counter = u32;
type Ratio = f32;

#[type_union]
pub type AnyField = String + Counter + Ratio;

#[type_union(super = AnyField)]
pub type NumberField = Counter + Ratio;

pub fn witness() -> AnyField {
    let number = NumberField::from(42u32);
    AnyField::from(number)
}
