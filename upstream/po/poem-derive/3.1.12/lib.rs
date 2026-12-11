use poem::{Route, get, handler as endpoint, web::Path};

#[endpoint]
pub async fn greet(Path(name): Path<String>) -> String {
    format!("Hello {name}")
}

#[poem_derive::handler]
fn status() -> &'static str {
    "ok"
}

pub fn routes() -> Route {
    Route::new()
        .at("/greet/:name", get(greet))
        .at("/status", get(status))
}

pub trait Greeting: Send + Sync + 'static {}

impl Greeting for u32 {}

#[endpoint]
pub async fn render<T>(_data: poem::web::Data<&T>) -> &'static str
where
    T: Greeting,
{
    "hello"
}

pub fn generic_endpoint() -> impl poem::Endpoint<Output = poem::Response> {
    render::<u32>::default()
}
