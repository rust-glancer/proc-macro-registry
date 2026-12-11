use k8s_openapi::{api::core::v1::ConfigMap, apimachinery::pkg::apis::meta::v1::ObjectMeta};
use kube::{CustomResource, KubeSchema, Resource as KubeResource};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(KubeResource)]
#[resource(inherit = ConfigMap)]
pub struct Config {
    pub metadata: ObjectMeta,
}

#[derive(KubeSchema, Serialize)]
#[x_kube(cel)]
pub struct Spec {
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
pub struct WidgetStatus {
    pub ready: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, CustomResource)]
#[kube(
    group = "example.test",
    version = "v1",
    kind = "Widget",
    root = "WidgetRoot",
    namespaced,
    status = "WidgetStatus"
)]
pub struct WidgetSpec {
    pub name: String,
}

pub fn new_widget(spec: WidgetSpec) -> WidgetRoot {
    WidgetRoot::new("sample", spec)
}

pub fn validate_schema(value: &serde_json::Value) -> Result<(), kube::core::cel::ValidationErrors> {
    Spec::validate_cel(value, None)
}

fn inherited<T: KubeResource<Scope = <ConfigMap as KubeResource>::Scope>>() {}
const _: fn() = inherited::<Config>;

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, CustomResource)]
#[kube(group = "example.test", version = "v1", kind = "Gadget", namespaced)]
pub struct GadgetSpec {
    pub enabled: bool,
}

pub fn new_gadget(spec: GadgetSpec) -> Gadget {
    Gadget::new("sample", spec)
}

fn has_gadget_spec<T: kube::core::object::HasSpec<Spec = GadgetSpec>>() {}
const _: fn() = has_gadget_spec::<Gadget>;
