use extargsparse_codegen::{extargs_map_function, ArgSet};
use extargsparse_worker::{argset::ArgSetImpl, funccall::ExtArgsParseFunc, namespace::NameSpaceEx};
use extargsparse_worker::{extargs_error_class, extargs_new_error};
use lazy_static::lazy_static;
use regex::Regex;
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::error::Error;
use std::sync::Arc;

#[derive(ArgSet)]
pub struct Child {
    pub value: i64,
}

#[derive(ArgSet)]
pub struct Config {
    pub enabled: bool,
    pub count: u32,
    pub names: Vec<String>,
    pub child: Child,
}

pub fn on_load(
    _ns: NameSpaceEx,
    _args: Option<Arc<RefCell<dyn ArgSetImpl>>>,
    _ctx: Option<Arc<RefCell<dyn Any>>>,
) -> Result<(), Box<dyn Error>> {
    Ok(())
}

#[extargs_map_function(on_load)]
pub fn configure() {}
