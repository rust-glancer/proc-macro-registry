use rouge_core::{View, component, text, view};

#[component]
pub fn label(#[prop(default)] active: bool) -> impl View {
    text(if active { "active" } else { "inactive" })
}

pub fn sample() -> impl View {
    view! { <label active /> }
}

#[rouge_core::test]
fn constructs_view() {
    let _ = sample();
}
