#![allow(dead_code)]

#[derive(buildstructor::Builder)]
pub struct Request<T> {
    retries: usize,
    timeout: Option<T>,
    name: String,
}

pub struct Retry(u32);

#[buildstructor::buildstructor]
impl Retry {
    #[builder]
    pub fn new(count: u32) -> Self {
        Self(count)
    }
}

pub struct Delay(u64);

#[allow(deprecated)]
#[buildstructor::builder]
impl Delay {
    pub fn new(milliseconds: u64) -> Self {
        Self(milliseconds)
    }
}

fn build() -> (Request<u32>, Retry, Delay) {
    (
        Request::builder()
            .retries(2)
            .timeout(30_u32)
            .name("state")
            .build(),
        Retry::builder().count(1).build(),
        Delay::builder().milliseconds(100).build(),
    )
}

pub struct Checked(u32);

#[buildstructor::buildstructor]
impl Checked {
    #[builder]
    pub fn new(count: u32) -> Result<Self, &'static str> {
        if count == 0 {
            Err("count is zero")
        } else {
            Ok(Self(count))
        }
    }
}

pub fn checked_builder() -> Result<Checked, &'static str> {
    Checked::builder().count(1).build()
}
