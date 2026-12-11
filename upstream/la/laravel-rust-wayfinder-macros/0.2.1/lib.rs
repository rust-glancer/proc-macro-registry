use laravel_rust_wayfinder::{Page, SharedProps, typescript};

#[typescript]
pub struct Profile {
    pub email: String,
}

#[derive(Page)]
#[page("users/Index")]
pub struct Users {
    pub name: String,
    #[page(omit_if_none)]
    pub count: Option<u32>,
}

#[derive(SharedProps)]
pub struct Shared {
    pub site_title: String,
}
