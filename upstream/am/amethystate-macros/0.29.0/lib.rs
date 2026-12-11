use amethystate::{AmeData, amethystate, migrate};

mod v1 {
    use amethystate::amethystate;

    #[amethystate(as_root, version = 1)]
    pub struct Profile {
        pub name: String,
    }
}

#[amethystate(as_root, version = 2)]
pub struct Profile {
    pub title: String,
}

#[migrate]
#[rename(name => title)]
fn upgrade(old: AmeData<v1::Profile>) -> amethystate::MigrationResult<AmeData<Profile>> {
    Ok(AmeData::<Profile> { title: old.name })
}

pub fn check(profile: &Profile) -> String {
    profile.title().get().to_owned()
}
