use cosmwasm_std::{Empty, QueryRequest};
use desmos_std_derive::CosmwasmExt;

#[derive(PartialEq, prost::Message, CosmwasmExt)]
#[proto_message(type_url = "/desmos.Query")]
#[proto_query(path = "/desmos.Query/Status", response_type = Response)]
pub struct Query {
    #[prost(uint32, tag = "1")]
    pub id: u32,
}

#[derive(PartialEq, prost::Message, serde::Serialize, serde::Deserialize, CosmwasmExt)]
#[proto_message(type_url = "/desmos.Response")]
pub struct Response {
    #[prost(bool, tag = "1")]
    pub ready: bool,
}

pub fn request(id: u32) -> QueryRequest<Empty> {
    Query { id }.into()
}
