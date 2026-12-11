use hyperlane::*;
use hyperlane_macros::{
    OpenApiSchema, context, import, openapi, request_body, request_body_json,
    request_body_json_result, request_query, route,
};

#[derive(OpenApiSchema, serde::Deserialize)]
pub struct Payload {
    pub id: u32,
}

pub trait Format {}
#[import(crate::Format)]
pub fn apply_import() {}

#[route("/test")]
#[openapi(path = "/test", method = "POST", request_schema = Payload)]
pub struct Test;

impl ServerHook for Test {
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    #[request_body(raw)]
    #[request_body_json(payload: Payload)]
    #[request_body_json_result(candidate: Payload)]
    #[request_query("term" => term)]
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        let borrowed = unsafe { context!(ctx) };
        let _ = (raw, payload, candidate, term, stream, borrowed);
        Status::Continue
    }
}
