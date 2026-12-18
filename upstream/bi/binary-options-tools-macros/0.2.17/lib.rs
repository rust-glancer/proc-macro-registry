use binary_options_tools_core::error::CoreResult;
use binary_options_tools_macros::{timeout, ActionImpl, RegionImpl};

pub trait ActionName {
    fn name(&self) -> &str;
}

#[derive(ActionImpl)]
#[action(name = "list")]
pub struct List;

#[derive(RegionImpl)]
#[region(path = "regions.json")]
pub struct Locations;

#[timeout(2)]
async fn query(value: u32) -> CoreResult<u32> {
    Ok(value)
}
