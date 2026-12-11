use wasserxr::scene::Scene;
use wasserxr::{
    Uuid, asset_type, asset_type_creator, attacher, component, component_creator, detacher, system,
};

#[component]
struct Counter {
    count: u32,
    #[none]
    _cache: u32,
}

#[component_creator(Counter)]
fn make_counter(_: &mut Scene) -> Option<Counter> {
    Some(Counter {
        count: 0,
        _cache: 0,
    })
}

#[asset_type]
struct Sample {
    value: u32,
    #[none]
    _hidden: u32,
}

#[asset_type_creator(Sample)]
fn make_asset(_: &mut Scene, _: &str) -> Option<Sample> {
    Some(Sample {
        value: 0,
        _hidden: 0,
    })
}

#[attacher(tick)]
fn initialize(_: &mut Scene) {}

#[detacher(tick)]
fn cleanup(_: &mut Scene) {}

#[system(entities = [["Counter"]])]
fn tick(_: &mut Scene, _: Vec<Vec<Uuid>>) {}
