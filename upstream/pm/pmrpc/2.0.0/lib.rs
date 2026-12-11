#[derive(Clone, Debug)]
pub struct Fetch;

#[derive(Clone, Debug)]
pub struct Reply;

pmrpc::define_requests! {
    (Clone)
    Fetch => Reply,
}
