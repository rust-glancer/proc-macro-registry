#![allow(dead_code)]

use gpui::{Action, App, AppContext, IntoElement, RenderOnce, Styled, VisualContext, Window};

#[derive(Clone, PartialEq, Action)]
#[action(namespace = witness, no_json, no_register)]
struct Refresh;

gpui::register_action!(Refresh);

#[derive(IntoElement)]
struct Label;

impl RenderOnce for Label {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        gpui::div()
    }
}

#[derive(gpui_macros::Render)]
struct Empty;

#[derive(AppContext, VisualContext)]
struct Context<'a> {
    #[app]
    app: &'a mut App,
    #[window]
    window: &'a mut Window,
}

fn style_examples() -> impl IntoElement {
    gpui::div()
        .visible()
        .m_1()
        .p_2()
        .relative()
        .top_0()
        .overflow_hidden()
        .cursor_pointer()
        .border_1()
        .shadow_sm()
}

fn action_name() -> &'static str {
    Refresh.name()
}

fn on_failure() {}

#[gpui::test(iterations = 2, on_failure = "on_failure")]
fn smoke() {}

#[derive(
    gpui::Styled, gpui::ParentElement, gpui::InteractiveElement, gpui::StatefulInteractiveElement,
)]
struct Card {
    #[style]
    refinement: gpui::StyleRefinement,
    #[children]
    children: Vec<gpui::AnyElement>,
    #[interactivity]
    state: gpui::Interactivity,
}
