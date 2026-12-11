use formbeam::FormPartial;

#[derive(formbeam_derive::Form)]
pub struct Profile {
    pub name: String,
    pub age: Option<u32>,
}

pub fn parse(profile: &ProfileRaw) -> Result<Profile, &'static str> {
    profile.form()
}
