//! A schema declaration, an instance ID, and a raw JSON representation.

use gts::GtsInstanceId;

#[derive(schemars::JsonSchema, gts_macros::GtsTraitsSchema)]
pub struct TopicTraits {
    pub retained: bool,
}

#[gts_macros::struct_to_gts_schema(
    dir_path = "schemas",
    base = true,
    type_id = gts_id!("acme.core.events.topic.v1~"),
    description = "Example topic",
    properties = "id,name"
)]
pub struct Topic {
    pub id: GtsInstanceId,
    pub name: String,
}

pub const ID: &str = gts_macros::gts_id!("acme.core.events.topic.v1~vendor.app.orders.created.v1");

#[test]
fn the_typed_and_raw_instances_share_the_identifier() {
    let value = gts_macros::gts_instance!(Topic {
        id: gts_id!("acme.core.events.topic.v1~vendor.app.orders.created.v1"),
        name: "orders".to_owned(),
    });
    let raw = gts_macros::gts_instance_raw!({
        "id": gts_id!("acme.core.events.topic.v1~vendor.app.orders.created.v1"),
        "name": "orders",
    });
    assert_eq!(value.id.as_ref(), ID);
    assert_eq!(raw["id"].as_str(), Some(ID));
    assert_eq!(raw["name"].as_str(), Some(value.name.as_str()));
}
