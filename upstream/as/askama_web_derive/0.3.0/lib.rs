use askama::Template;
use askama_web::WebTemplate;
use axum::response::IntoResponse;

#[derive(Template, WebTemplate)]
#[template(source = "Hello {{ name }}", ext = "html")]
pub struct Greeting<'a> {
    pub name: &'a str,
}

#[derive(Template, askama_web_derive::WebTemplate)]
#[template(source = "Ready", ext = "html")]
pub struct Ready;

pub fn page(name: &str) -> impl IntoResponse + '_ {
    Greeting { name }
}

macro_rules! capture {
    (
        ident: [$name:ident],
        impl_generics: [$($original:tt)*],
        ty_generics: [$($types:tt)*],
        where_clause: [],
        ex_params: [$extra:lifetime],
        ex_impl_generics: [$($extended:tt)*],
        ex_ty_generics: [$($extended_types:tt)*],
        ex_where_clause: [],
    ) => {
        pub fn framework_callback$($extended)*(_: &$extra str) {}
    };
}

askama_web_derive::impl_framework! {
    capture!([struct TemplateParts<'template>(&'template str);] <'request>);
}
