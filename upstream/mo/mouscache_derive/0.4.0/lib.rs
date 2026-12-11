extern crate mouscache;
#[macro_use]
extern crate mouscache_derive;

#[derive(Cacheable)]
pub struct Ticket {
    pub id: u64,
    pub subject: String,
}

#[derive(Cacheable)]
#[cache(expires = "60", rename = "Reading")]
pub struct Book {
    pub pages: usize,
}
