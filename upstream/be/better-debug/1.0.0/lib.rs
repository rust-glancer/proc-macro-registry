use better_debug::BetterDebug;

pub struct Secret;

#[derive(BetterDebug)]
pub struct User {
    #[better_debug(rename_to = "user")]
    pub name: String,
    #[better_debug(secret)]
    pub token: Secret,
    #[better_debug(ignore = true)]
    pub internal: Secret,
}

pub fn format(user: &User) -> String {
    format!("{user:?}")
}
