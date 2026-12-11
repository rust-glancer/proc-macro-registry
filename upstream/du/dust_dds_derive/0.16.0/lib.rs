use dust_dds::infrastructure::type_support::DdsType;
use dust_dds::xtypes::dynamic_type::DynamicType;
use dust_dds::xtypes::type_support::TypeSupport;

#[derive(DdsType)]
#[dust_dds(name = "Status", extensibility = "appendable")]
pub struct Packet {
    #[dust_dds(key)]
    pub id: u32,
    #[dust_dds(optional)]
    pub message: Option<String>,
}

#[derive(TypeSupport)]
pub struct Value {
    pub id: u32,
}

pub fn packet_type() -> DynamicType<'static> {
    Packet::get_type()
}

pub fn value_type() -> DynamicType<'static> {
    Value::get_type()
}
