#![allow(dead_code, deprecated)]

use strum::{
    AsRefStr, AsStaticStr, Display, EnumCount, EnumDiscriminants, EnumIter, EnumMessage,
    EnumProperty, EnumString, EnumTable, EnumVariantNames, FromRepr, IntoStaticStr, ToString,
    VariantArray, VariantNames,
};

#[derive(AsRefStr, Display, EnumMessage, EnumProperty, EnumVariantNames, IntoStaticStr)]
#[strum(const_into_str)]
enum Shade {
    #[strum(serialize = "light", message = "Light shade", props(Level = 1))]
    Pale,
    Dark,
}

#[derive(AsStaticStr, ToString, VariantNames)]
enum Season {
    Winter,
}

#[derive(EnumCount, EnumIter, EnumTable)]
enum Slot {
    First,
    #[strum(disabled)]
    Reserved(u8),
    Last,
}

#[derive(FromRepr, VariantArray, PartialEq)]
#[repr(u16)]
enum Code {
    First = 1,
    Last = 3,
}

const CODE: Option<Code> = Code::from_repr(3);
const SHADE: &str = Shade::Dark.into_str();

#[derive(EnumDiscriminants)]
#[strum_discriminants(name(PayloadKind), vis(pub(crate)))]
pub enum Payload<T> {
    Empty,
    Value(T),
}

#[derive(EnumString)]
enum Shape {
    Circle,
}

#[derive(EnumString)]
enum Setting {
    Local,
    #[strum(default)]
    Custom(String),
}

#[derive(Debug)]
struct BadInput;

fn bad_input(_: &str) -> BadInput {
    BadInput
}

#[derive(EnumString)]
#[strum(parse_err_ty = BadInput, parse_err_fn = bad_input)]
enum Valid {
    Yes,
}

fn generated(shade: &Shade, season: &Season, slot: Slot, payload: &Payload<u8>) {
    use strum::{AsStaticRef as _, EnumMessage as _, EnumProperty as _, IntoEnumIterator as _};
    use strum::{EnumCount as _, VariantArray as _, VariantNames as _};

    let _: &str = shade.as_ref();
    let _: &'static str = shade.into();
    let _: &'static str = season.as_static();
    let _: String = shade.to_string();
    let _: String = season.to_string();
    let _: Option<&'static str> = shade.get_message();
    let _: Option<i64> = shade.get_int("Level");
    let _: &'static [&'static str] = Shade::VARIANTS;
    let _: &'static [&'static str] = Season::VARIANTS;
    let _: &'static [Code] = Code::VARIANTS;
    let _: usize = Slot::COUNT;
    let _: SlotIter = Slot::iter();
    let _: PayloadKind = payload.into();
    let mut table = SlotTable::new(1, 2);
    table[slot] = 3;
    let _: SlotTable<String> = table.transform(|_, value| value.to_string());
    let _: Result<Shape, strum::ParseError> = Shape::try_from("Circle");
    let _: Setting = "other".into();
    let _: Result<Valid, BadInput> = "yes".parse();
}

#[derive(EnumIter, FromRepr)]
pub enum TypedSlot<T>
where
    T: Default,
{
    Empty,
    Value(T),
}

fn typed_slot() {
    use strum::IntoEnumIterator as _;

    let _: TypedSlotIter<u8> = TypedSlot::iter();
    let _: Option<TypedSlot<u8>> = TypedSlot::from_repr(1);
}
