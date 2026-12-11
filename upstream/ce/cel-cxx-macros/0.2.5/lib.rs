use cel_cxx::{values::Value, Opaque};

#[derive(Opaque, Debug, Clone, PartialEq)]
#[cel_cxx(type = "team.Person")]
#[cel_cxx(display)]
pub struct Person {
    pub id: u32,
}

pub fn unwrap(value: &Value) -> Option<&Person> {
    value.try_into().ok()
}
