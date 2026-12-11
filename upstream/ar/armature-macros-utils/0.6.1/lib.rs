pub fn html(body: String) -> Result<armature_core::HttpResponse, armature_core::Error> {
    armature_macros_utils::ensure!(!body.is_empty(), "body is required");
    armature_macros_utils::html!(ok, body)
}

pub fn request() -> armature_core::HttpRequest {
    let payload = serde_json::json!({"enabled": true});
    armature_macros_utils::test_request!(POST "/api", payload)
}

pub fn assert_id(response: &armature_core::HttpResponse, id: u32) {
    armature_macros_utils::assert_json!(response, { "id": id });
}
