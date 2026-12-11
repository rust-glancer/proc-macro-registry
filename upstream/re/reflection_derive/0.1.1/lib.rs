use reflection::Reflection;

#[derive(reflection_derive::Reflection)]
pub struct Profile {
    pub name: String,
}

pub fn describe() -> reflection::Name {
    Profile::name()
}
