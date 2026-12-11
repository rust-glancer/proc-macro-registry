use jcers::{JceGet, JcePut};

#[derive(Default, JceGet, JcePut)]
pub struct Entry {
    #[jce(0)]
    pub key: String,
    #[jce(2)]
    pub count: i32,
}
