use hodei_authz::{HodeiAction, HodeiEntity};
use hodei_hrn::api::Hrn;

#[derive(HodeiEntity)]
#[hodei(entity_type = "Example::Document")]
pub struct Document {
    pub id: Hrn,
    pub title: String,
}

#[derive(HodeiAction)]
#[hodei(namespace = "Example")]
pub enum Action {
    #[hodei(principal = "Example::User", resource = "Example::Document")]
    View,
}
