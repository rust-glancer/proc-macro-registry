use maudit::route::{PageContext, PageParams, RenderResult, Route};
use maudit_macros::{Params, markdown_entry, route};

#[route("/home")]
pub struct Home;

impl Route for Home {
    fn render(&self, _ctx: &mut PageContext) -> impl Into<RenderResult> {
        "home"
    }
}

#[markdown_entry]
pub struct Article {
    #[serde(rename = "subject")]
    pub title: String,
}

#[derive(Params)]
pub struct Input {
    pub id: u64,
    pub page: Option<u32>,
}
