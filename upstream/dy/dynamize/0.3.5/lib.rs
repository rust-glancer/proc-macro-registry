pub struct ReadError;

#[dynamize::dynamize]
pub trait Reader {
    type Error: Into<ReadError>;

    fn read(&self, route: String) -> Result<Vec<u8>, Self::Error>;
}

#[dynamize::dynamize]
pub trait Inventory {
    fn count(&self, depot: u32) -> u64;

    fn ping(&self);
}
