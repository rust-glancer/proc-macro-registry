#![allow(dead_code)]

use nsh_core::element::{AssetFile, IntoElement, JsValue, Registry, view};
use nsh_core::js::{host::HostProps, ops::JsOps};
use nsh_macros::{
    Event, HostProps, JsObject, JsOps, PropEnum, Props, assets, component, methods, module,
    native_components, native_module,
};

#[derive(Clone, PartialEq, Props)]
pub struct PanelProps {
    #[prop(default = false)]
    enabled: bool,
}

#[derive(Event)]
enum Changed {
    Ready,
}

#[derive(JsObject)]
struct Value {
    text: String,
}

#[derive(PropEnum)]
enum Weight {
    #[prop(rename = "semibold")]
    SemiBold,
}

const FLUSH: i32 = 1;

#[derive(JsOps)]
enum Operation {
    #[op(code = FLUSH)]
    Flush,
}

#[derive(HostProps)]
enum Setting {
    Internal,
}

#[component]
pub fn Panel(props: PanelProps) -> impl IntoElement {
    let _ = props;
    view()
}

#[native_module("witness/native")]
fn register(registry: &mut Registry) {
    registry.register::<Panel>();
}

#[native_components(windows)]
fn windows_components(_components: &()) {}

pub struct Counter;

#[methods]
impl Counter {
    pub fn reset(&self) {}
}

#[module]
pub struct Utils;

#[module]
impl Utils {
    pub const ENABLED: bool = true;
}

fn check() {
    let _: &[nsh_core::element::Method] = <Counter as nsh_core::element::Api>::METHODS;
    let _: &[nsh_core::element::Constant] = <Utils as nsh_core::element::Module>::CONSTANTS;
    let _: Registry = registry();
    let _: &'static [AssetFile] = assets!();
    let _: PanelProps = PanelProps::default();
    let _: &str = nsh_core::element::PropEnum::js_name(&Weight::SemiBold);
    let _: bool = Setting::Internal.same_kind(&Setting::Internal);
    let _: fn(&mut nsh_core::element::TsTypes) -> String = Value::ts_type;
    let _: fn(&mut nsh_core::element::TsTypes, &mut Vec<nsh_core::js::ops::OpMethod>) =
        Operation::methods;
}
