#[derive(partial_struct::Partial)]
#[partial(derive(Clone, Debug))]
pub struct Account {
    pub name: String,
    pub active: bool,
}

pub fn project(value: Account) -> PartialAccount {
    value.into()
}
