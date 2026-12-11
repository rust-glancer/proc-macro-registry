use ntui::{Element, Hooks, component, element};

#[component]
pub fn Banner(_hooks: &mut Hooks) -> Element {
    element! { Text(content: "Status") }
}

pub fn page() -> Element {
    let rows = [
        element! { Banner },
        element! { View(gap: 1) { Text(content: "Example") } },
        element! { Text(key: "ready", content: "Ready") },
    ];
    element! { Fragment { #(rows) } }
}
