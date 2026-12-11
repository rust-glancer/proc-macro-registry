use yew_nested_router::target::Target;

#[derive(Clone, PartialEq, Eq, yew_nested_router_macros::Target)]
pub enum Page {
    #[target(index)]
    Home,
    #[target(rename = "settings")]
    Preferences,
}

pub fn from_path(parts: &[&str]) -> Option<Page> {
    Page::parse_path(parts)
}
