#[pakem::pakem_form]
pub struct Form {
    #[rule("required")]
    pub name: String,
    #[rule("email")]
    pub email: String,
}

#[derive(pakem::PakemModel)]
#[table("records")]
pub struct Record {
    #[primary_key]
    pub key: i64,
    #[column("record_name")]
    pub name: String,
}
