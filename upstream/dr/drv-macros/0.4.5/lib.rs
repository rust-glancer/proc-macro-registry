#[derive(drv::Input)]
pub struct Query<'a> {
    pub text: &'a str,
    pub code: u32,
}

#[drv::memo(single)]
pub fn square(value: u32) -> u32 {
    value * value
}

#[drv::memo(lru = 8)]
pub fn size(left: String, right: String) -> usize {
    left.len() + right.len()
}

pub fn snapshot(value: &Query<'_>) -> __DrvQuery {
    drv::ToStatic::to_static(value)
}

#[derive(drv::Input)]
pub struct Request<'a>(pub &'a str);

pub fn snapshot_request(value: &Request<'_>) -> __DrvRequest {
    drv::ToStatic::to_static(value)
}
