static_serve::embed_assets!("assets", strip_html_ext = true);

pub fn index() -> axum::routing::MethodRouter {
    static_serve::embed_asset!("assets/index.html", compress = true)
}
