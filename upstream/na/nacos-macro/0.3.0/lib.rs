mod api {
    pub mod plugin {
        pub struct RequestResource {
            pub request_type: String,
            pub namespace: Option<String>,
            pub group: Option<String>,
            pub resource: Option<String>,
        }
    }
}

mod common {
    pub mod remote {
        pub mod grpc {
            pub mod message {
                use std::{borrow::Cow, collections::HashMap, fmt::Debug};

                use serde::{Serialize, de::DeserializeOwned};

                use crate::api::plugin::RequestResource;

                pub trait GrpcMessageData:
                    Debug + Clone + Serialize + DeserializeOwned + Send
                {
                    fn identity<'a>() -> Cow<'a, str>;
                }

                pub trait GrpcRequestMessage: GrpcMessageData {
                    fn header(&self, key: &str) -> Option<&String>;
                    fn headers(&self) -> &HashMap<String, String>;
                    fn take_headers(&mut self) -> HashMap<String, String>;
                    fn add_headers(&mut self, map: HashMap<String, String>);
                    fn request_id(&self) -> Option<&String>;
                    fn module(&self) -> &str;
                    fn request_resource(&self) -> Option<RequestResource>;
                }

                pub trait GrpcResponseMessage: GrpcMessageData {
                    fn request_id(&self) -> Option<&String>;
                    fn result_code(&self) -> i32;
                    fn error_code(&self) -> i32;
                    fn message(&self) -> Option<&String>;
                    fn is_success(&self) -> bool;
                }
            }
        }
    }
}

#[nacos_macro::request(identity = "ConfigQueryRequest", module = "config")]
pub struct Query {
    pub changed: bool,
}

#[nacos_macro::request(identity = "ServiceListRequest", module = "naming")]
pub struct List {
    pub max_results: u32,
}

#[nacos_macro::response(identity = "HealthCheckResponse", module = "internal")]
pub struct Health {
    pub healthy: bool,
}

pub fn status() -> bool {
    use common::remote::grpc::message::{GrpcRequestMessage, GrpcResponseMessage};

    Query::default().request_resource().is_some() && Health::ok().is_success()
}
