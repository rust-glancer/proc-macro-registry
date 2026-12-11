use incurs::schema::IncurSchema;

#[derive(serde::Deserialize, incurs::Args)]
pub struct Args {
    pub id: u64,
}

#[derive(serde::Deserialize, incurs::Options)]
pub struct Options {
    #[incurs(alias = "n", default = 10)]
    pub count: u64,
}

#[derive(serde::Deserialize, incurs::Env)]
pub struct Env {
    #[incurs(env = "MODE", default = "development")]
    pub mode: String,
}

pub fn metadata() -> Vec<incurs::schema::FieldMeta> {
    Env::fields()
}
