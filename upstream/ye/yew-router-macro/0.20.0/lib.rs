use yew_router::Routable;

#[derive(Clone, Debug, PartialEq, Routable)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/posts/:id")]
    Post { id: u32 },
    #[not_found]
    #[at("/404")]
    Missing,
}

#[derive(Clone, Debug, PartialEq, yew_router_macro::Routable)]
pub enum AboutPage {
    #[at("/about")]
    About,
}

pub fn path(id: u32) -> String {
    let _ = Route::default();
    Route::Post { id }.to_path()
}
