use osmosis_std_derive::CosmwasmExt;

pub mod shim {
    pub struct Any {
        pub type_url: String,
        pub value: Vec<u8>,
    }
}

#[derive(Clone, prost::Message, CosmwasmExt)]
#[proto_message(type_url = "/demo.Get")]
#[proto_query(path = "/demo.Service/Get", response_type = Response)]
pub struct Request {
    #[prost(string, tag = "1")]
    pub key: String,
}

#[derive(Clone, prost::Message, CosmwasmExt, serde::Deserialize)]
#[proto_message(type_url = "/demo.Response")]
pub struct Response {
    #[prost(string, tag = "1")]
    pub value: String,
}
