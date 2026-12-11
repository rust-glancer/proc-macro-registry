use deser::{
    Deserialize as Read, Serialize as Write, open_enum as tagged_shapes, variant as shape_variant,
};

#[tagged_shapes(tag = "type", content = "body")]
pub trait Shape: Send + Sync {
    fn area(&self) -> u32;
}

#[derive(Read, Write)]
pub struct Square {
    side: u16,
    #[deser(default)]
    rounding: u16,
}

#[shape_variant(rename = "square", alias = "box")]
impl Shape for Square {
    fn area(&self) -> u32 {
        u32::from(self.side) * u32::from(self.side)
    }
}

#[test]
fn the_open_enum_and_variant_use_deser_traits() {
    use deser::{Deserialize, OpenEnum, OpenEnums, OpenVariant, Serialize};

    fn assert_open<T: ?Sized + OpenEnum, V: OpenVariant<T>>() {}
    fn assert_codec<T: Serialize + for<'de> Deserialize<'de>>() {}
    assert_open::<dyn Shape, Square>();
    assert_codec::<Square>();
    assert_codec::<Box<dyn Shape>>();
    let mut variants = OpenEnums::new();
    variants.register::<dyn Shape, Square>().unwrap();
}
