use cling::prelude::{cling_handler, Collect, Run};

#[derive(Clone, Collect)]
pub struct Context {
    pub root: String,
}

#[cling_handler]
pub async fn handle() {}

#[derive(Clone, Run)]
#[cling(run = "handle")]
pub struct Build;

#[derive(Clone, Run)]
pub enum Action {
    Build(Build),
    #[cling(run = "handle")]
    Clean,
}
