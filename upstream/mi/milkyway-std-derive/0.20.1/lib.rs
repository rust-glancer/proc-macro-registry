use milkyway_std_derive::CosmwasmExt;

pub mod shim {
    pub struct Any {
        pub type_url: String,
        pub value: Vec<u8>,
    }
}

#[derive(prost::Message, CosmwasmExt)]
#[proto_message(type_url = "/demo.Msg")]
pub struct Msg {
    #[prost(uint64, tag = "1")]
    pub id: u64,
}

#[derive(serde::Deserialize)]
pub struct Answer {}

#[derive(prost::Message, CosmwasmExt)]
#[proto_message(type_url = "/demo.Query")]
#[proto_query(response_type = Answer, path = "/demo/Query")]
pub struct Query {
    #[prost(uint64, tag = "1")]
    pub id: u64,
}
