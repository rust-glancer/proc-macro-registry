#![allow(dead_code)]

use keel_ui::Component;

#[derive(Clone, keel_ui::StableKey)]
enum Filter {
    All,
    Active,
}

#[derive(keel_ui::Storable)]
struct Record {
    name: String,
}

#[derive(Clone, Copy, keel_ui::SurfaceRoles)]
enum Surface {
    Canvas,
    Sidebar,
}

#[derive(keel_ui_macros::FormSchema, keel_ui_macros::TableSchema)]
struct Query {
    #[schema(required, sortable, filterable)]
    name: String,
}

#[keel_ui::component]
fn Title(name: String) -> Component {
    keel_ui::text(name)
}

fn view() -> Component {
    Title("Search".to_owned())
}
