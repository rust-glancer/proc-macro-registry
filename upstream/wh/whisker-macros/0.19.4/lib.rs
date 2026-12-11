use whisker::prelude::*;

struct Platform;

#[whisker::WhiskerModule]
impl whisker::WhiskerModule for Platform {
    type Definition = u16;

    fn definition() -> Self::Definition {
        5
    }
}

#[whisker::main]
fn app() -> Element {
    let style = whisker_css::css!(flex_grow: 1.0);
    whisker::render! { View(style: style) { Text(value: "Hello") } }
}

pub fn check() -> (Element, Element, u16, u64) {
    (
        __whisker_application(),
        whisker::compose! { Text(value: "Composition") },
        __whisker_module_definition(),
        __whisker_application_hash(),
    )
}
