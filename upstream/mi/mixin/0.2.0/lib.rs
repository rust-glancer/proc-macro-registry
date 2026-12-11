#[mixin::declare]
pub struct HasId {
    id: u32,
}

#[mixin::expand]
impl HasId {
    pub fn id(&self) -> u32 {
        self.id
    }
}

#[mixin::insert(HasId)]
pub struct Record {}

pub fn record_id() -> u32 {
    Record { id: 1 }.id()
}
