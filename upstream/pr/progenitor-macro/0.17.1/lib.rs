use progenitor::generate_api;

#[derive(Clone, Debug)]
pub struct State;

generate_api!(spec = "spec.json", inner_type = State, interface = Builder,);

pub fn generated_client_type(client: Client) -> Client {
    client
}
