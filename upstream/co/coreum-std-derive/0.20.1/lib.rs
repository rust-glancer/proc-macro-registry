use coreum_std_derive::CosmwasmExt;

#[derive(PartialEq, Eq, prost::Message, CosmwasmExt)]
#[proto_message(type_url = "/app.Status")]
pub struct Status {
    #[prost(uint32, tag = "1")]
    pub code: u32,
}

#[derive(PartialEq, Eq, prost::Message, CosmwasmExt)]
#[proto_query(path = "/app.Query/Status", response_type = Status)]
#[proto_message(type_url = "/app.Request")]
pub struct Request {}
