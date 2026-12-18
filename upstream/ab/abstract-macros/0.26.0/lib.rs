#[abstract_macros::abstract_response("my-contract")]
pub struct ContractResponse;

pub fn event(response: cosmwasm_std::Response, action: &str) -> cosmwasm_std::Response {
    abstract_macros::with_abstract_event!(response, "my-contract", action)
}
