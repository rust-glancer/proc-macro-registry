use std::sync::Arc;

use armature_proc_macro::{Body, Param, Query, Validate, controller, injectable};
use serde::Deserialize;

#[derive(Body, Deserialize, Validate)]
pub struct Payload {
    #[validate(length(min = 1, max = 40))]
    pub message: String,
}

#[derive(Query, Deserialize)]
pub struct Filter {
    pub page: Option<u32>,
}

#[derive(Param)]
pub struct Params {
    pub id: u32,
}

#[derive(Default)]
#[controller("/users")]
pub struct Users;

#[injectable]
pub struct Service {
    pub users: Arc<Users>,
}

pub fn parse(request: &armature_core::HttpRequest) -> Option<(Payload, Filter, Params)> {
    Some((
        Payload::from_request_opt(request)?,
        Filter::from_query_opt(request)?,
        Params::from_request_opt(request)?,
    ))
}

#[armature_proc_macro::module(exports: [Service])]
pub struct Application;

pub fn application() -> impl armature_core::Module {
    Application
}
