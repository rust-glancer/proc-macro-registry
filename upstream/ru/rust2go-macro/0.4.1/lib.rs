use rust2go::R2G;

#[derive(R2G)]
pub struct Source {
    timestamp: u64,
}

#[derive(R2G)]
pub struct Request {
    id: u32,
    name: String,
    keys: Vec<u64>,
    hint: Option<bool>,
    source: Source,
}

pub fn restore(request: &RequestRef) -> Request {
    rust2go::FromRef::from_ref(request)
}
