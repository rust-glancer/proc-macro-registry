use topcoat::{
    Result,
    context::Cx,
    router::{Body, ModuleLayer, Next, layer, path_param, query_params, response::Response},
};

path_param!(pub post_id: u64);
path_param!(pub slug);

#[query_params]
pub struct Filters {
    pub term: Option<String>,
}

pub fn id(cx: &Cx) -> std::result::Result<&u64, &std::num::ParseIntError> {
    post_id(cx)
}

#[layer]
pub async fn logging(cx: &Cx, body: Body, next: Next<'_>) -> Result<Response> {
    next.run(cx, body).await
}

pub fn logging_layer() -> impl ModuleLayer {
    logging
}
