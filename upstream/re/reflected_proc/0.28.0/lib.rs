use reflected::{Field, Reflected};

#[derive(Default, Reflected)]
pub struct User {
    id: i64,
    name: String,
    enabled: Option<bool>,
}

pub fn descriptors() -> (UserFields, &'static [Field<User>]) {
    let fields = UserFields {
        id: User::ID,
        name: User::NAME,
        enabled: User::ENABLED,
    };
    (fields, User::fields())
}
