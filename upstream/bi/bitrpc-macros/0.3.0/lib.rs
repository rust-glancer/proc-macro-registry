#[bitrpc::service(request = Request, response = Reply, client = Caller)]
pub trait Service {
    async fn add(&self, left: u32, right: u32) -> bitrpc::Result<u32>;
}
