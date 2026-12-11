#[derive(simple_builder::Builder)]
pub struct Request<T> {
    #[builder(required)]
    pub value: T,
    pub trace: Option<String>,
}

pub fn request() -> Request<u32> {
    Request::builder(7).trace("task".to_owned()).build()
}
