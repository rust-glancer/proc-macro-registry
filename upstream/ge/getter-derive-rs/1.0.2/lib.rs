use getter_derive_rs::Getter;

#[derive(Getter)]
pub struct Profile<'a> {
    name: String,
    description: &'a str,
}

pub fn name(profile: &Profile<'_>) -> String {
    profile.get_name()
}
