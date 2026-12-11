use toolkit_gts::{
    GtsInstanceId, gts_id, gts_instance, gts_type_schema, gts_type_schema_template, gts_uri,
};

toolkit_gts::declare_gts_inventory!();

#[gts_type_schema(
    dir_path = "schemas",
    type_id = gts_id!("test.cf.toolkit_gts.fixture.v1~"),
    description = "An editor fixture",
    properties = "id,name",
    base = true
)]
pub struct Fixture {
    pub id: GtsInstanceId,
    pub name: String,
}

#[gts_type_schema_template(
    dir_path = "schemas",
    type_id = gts_id!("test.cf.toolkit_gts.template.v1~"),
    description = "An editor fixture",
    properties = "id,name",
    base = true
)]
pub struct Template {
    pub id: GtsInstanceId,
    pub name: String,
}

#[toolkit_gts::local::gts_type_schema(
    dir_path = "schemas",
    type_id = gts_id!("test.cf.toolkit_gts.local.v1~"),
    description = "An editor fixture",
    properties = "id,name",
    base = true
)]
pub struct Local {
    pub id: GtsInstanceId,
    pub name: String,
}

gts_instance! {
    #[gts_static(DEFAULT)]
    Fixture {
        id: gts_id!("test.cf.toolkit_gts.fixture.v1~test.cf.toolkit_gts.default_fixture.v1"),
        name: "default".to_owned(),
    }
}

toolkit_gts::local::gts_instance! {
    #[gts_static(LOCAL)]
    Local {
        id: gts_id!("test.cf.toolkit_gts.local.v1~test.cf.toolkit_gts.default_local.v1"),
        name: "local".to_owned(),
    }
}

pub const FIXTURE_ID: &str = gts_id!("test.cf.toolkit_gts.fixture.v1~");
pub const FIXTURE_URI: &str = gts_uri!("test.cf.toolkit_gts.fixture.v1~");

pub fn runtime_uri(id: String) -> String {
    gts_uri!(id)
}

gts_instance! {
    Fixture {
        id: gts_id!("test.cf.toolkit_gts.fixture.v1~test.cf.toolkit_gts.registered_fixture.v1"),
        name: "registered".to_owned(),
    }
}
