use soothfast_macros::{mock_seam, route};

#[route(
    spec = "inventory",
    operation = "get_item",
    method = "GET",
    path = "/items/{id}"
)]
pub async fn item(id: u64) -> u64 {
    id
}

pub struct Simulation;

impl soothfast::__private::MockSeam for Simulation {
    fn base_url(&self) -> String {
        String::new()
    }
}

#[mock_seam]
pub fn simulation(_mode: &str) -> Simulation {
    Simulation
}
