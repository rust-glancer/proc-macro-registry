use dioxus::prelude::*;

#[derive(Clone, PartialEq, Routable)]
pub enum Routes {
    #[redirect("/old", || Routes::Home {})]
    #[route("/", Landing)]
    Home {},
}

#[allow(non_snake_case)]
fn Landing() -> Element {
    VNode::empty()
}

pub fn parse_and_render() -> Element {
    let routes = Routes::try_from("/old").expect("registered redirect");
    let _ = Routes::SITE_MAP;
    routes.render(0)
}

#[derive(Clone, PartialEq, Routable)]
enum Outer {
    #[child("/nested")]
    Nested {
        #[child]
        routes: Routes,
    },
}

pub fn parse_child() -> Element {
    Outer::try_from("/nested").expect("nested route").render(0)
}
