#[derive(Clone, Debug, Eq, PartialEq, internet2::Api)]
#[api(encoding = "strict")]
pub enum Request {
    #[api(type = 1)]
    Hello(String),
    #[api(type = 5)]
    Empty,
}
