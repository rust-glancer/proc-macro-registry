use rand_derive2::RandGen;

#[derive(RandGen)]
pub struct Request {
    #[rand_derive(fixed = 2)]
    pub priority: u32,
    #[rand_derive(none)]
    pub source: Option<u32>,
}

#[derive(RandGen)]
pub enum Event {
    Started(#[rand_derive(some)] Option<u32>),
    Ended,
}

pub fn example() -> Request {
    Request::generate_random_customize(|request| request.priority = 1)
}

#[derive(RandGen)]
pub struct Custom {
    #[rand_derive(custom)]
    pub identifier: u64,
}

impl TestDataProviderForCustom for Custom {
    fn generate_identifier<R: rand::Rng + ?Sized>(_: &mut R) -> u64 {
        7
    }
}
