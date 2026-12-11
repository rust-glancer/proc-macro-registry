use routerama_macros::{FromQuery, ToQuery, resolver};

#[derive(FromQuery, ToQuery)]
pub struct Filter {
    pub term: String,
}

#[resolver]
pub enum Routes {
    #[route(GET, "/")]
    Home,
}
