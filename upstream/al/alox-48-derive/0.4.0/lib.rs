use alox_48::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[marshal(class = "Account", enforce_class)]
pub struct Record {
    #[marshal(rename = "identifier")]
    pub id: i64,
    #[marshal(skip)]
    pub cache: bool,
}

#[derive(Deserialize, Serialize)]
#[marshal(class = "AccountId", enforce_class)]
pub struct Id(i64);
