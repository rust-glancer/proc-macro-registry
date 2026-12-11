#[bobtail::bob]
pub fn add(a: u8, #[tail] b: Option<u8>) -> u8 {
    a + b.unwrap_or(0)
}

pub struct Counter;

#[bobtail::block]
impl Counter {
    #[bob]
    pub fn add(&self, #[tail] b: Option<u8>) -> u8 {
        b.unwrap_or(0)
    }
}

fn original() -> u8 {
    3
}

bobtail::define!(proxy => fn original() -> u8;);

pub fn via_proxy() -> u8 {
    proxy!()
}
