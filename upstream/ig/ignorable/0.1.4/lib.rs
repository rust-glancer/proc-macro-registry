#[derive(
    Eq,
    ignorable::PartialEq,
    ignorable::PartialOrd,
    ignorable::Ord,
    ignorable::Debug,
    ignorable::Hash,
)]
pub struct Record {
    pub key: u32,
    #[ignored(PartialEq, PartialOrd, Ord, Debug, Hash)]
    pub label: String,
}
