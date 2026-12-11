#![allow(dead_code)]

use open_gpui::{Action, App, AppContext, IntoElement, RenderOnce, Styled, VisualContext, Window};

#[derive(Clone, PartialEq, Action)]
#[action(namespace = witness, no_json, no_register)]
struct Refresh;

open_gpui::register_action!(Refresh);

#[derive(IntoElement)]
struct Label;

impl RenderOnce for Label {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        open_gpui::div()
            .visible()
            .m_1()
            .p_2()
            .relative()
            .top_0()
            .overflow_hidden()
    }
}

#[derive(open_gpui_macros::Render)]
struct Empty;

#[derive(AppContext, VisualContext)]
struct Context<'a> {
    #[app]
    app: &'a mut App,
    #[window]
    window: &'a mut Window,
}
