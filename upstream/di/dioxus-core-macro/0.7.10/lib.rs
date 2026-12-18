use dioxus::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct ManualCounterProps {
    pub count: u32,
}

fn initial_label() -> String {
    String::from("label")
}

#[derive(Clone, PartialEq, Props)]
pub struct LabelProps {
    #[props(default = initial_label())]
    pub label: String,
}

#[derive(Clone, PartialEq, Props)]
pub struct SkippedProps {
    #[props(skip, default)]
    pub count: u32,
}

#[component]
pub fn Counter(mut count: u32) -> Element {
    count += 1;
    let _ = count;
    dioxus_core::VNode::empty()
}

// In debug builds rsx! also needs the signals feature for hot reloading.
#[cfg(not(debug_assertions))]
#[component]
pub fn Label(props: LabelProps) -> Element {
    let class_name = "note";
    rsx! { div { class: class_name, {props.label} } }
}

pub fn manual_props() -> (ManualCounterProps, LabelProps, SkippedProps) {
    (
        ManualCounterProps::builder().count(1).build(),
        LabelProps::builder().build(),
        SkippedProps::builder().build(),
    )
}

#[derive(Clone, PartialEq, Props)]
pub struct OptionalProps {
    pub count: Option<u32>,
}

pub fn optional_props() -> (OptionalProps, OptionalProps) {
    (
        OptionalProps::builder().build(),
        OptionalProps::builder().count(2_u32).build(),
    )
}

pub fn component_props() -> CounterProps {
    CounterProps::builder().count(1).build()
}

#[component]
pub fn Caption(#[props(default = initial_label())] text: String) -> Element {
    let _ = text;
    dioxus_core::VNode::empty()
}

pub fn default_caption() -> String {
    let props = CaptionProps::builder().build();
    props.text
}
