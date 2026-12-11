use gdnative::prelude::*;

#[derive(ToVariant, FromVariant)]
pub struct Packet {
    #[variant(with = "codec")]
    pub data: u32,
    #[variant(skip_from_variant)]
    pub state: String,
}

#[derive(OwnedToVariant)]
pub struct OwnedPacket {
    pub data: u32,
    #[variant(skip_to_variant)]
    pub state: String,
}

#[derive(FromVarargs)]
pub struct Args {
    pub count: u32,
    #[opt]
    pub label: String,
    #[skip]
    pub internal: String,
}

#[derive(NativeClass)]
#[inherit(Node)]
#[user_data(user_data::LocalCellData<Self>)]
#[register_with(register)]
#[no_constructor]
pub struct Tool;

fn register(_: &ClassBuilder<Tool>) {}

#[profiled(tag = "physics/update")]
pub fn update() {}

mod codec {
    use gdnative::prelude::*;

    pub fn to_variant(value: &u32) -> Variant {
        value.to_variant()
    }

    pub fn from_variant(value: &Variant) -> Result<u32, FromVariantError> {
        u32::from_variant(value)
    }
}
