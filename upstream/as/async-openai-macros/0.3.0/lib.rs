#![allow(dead_code)]

struct Client;

#[derive(Debug)]
struct OpenAIError;

impl Client {
    #[async_openai_macros::byot(T0 = Clone, R = Copy)]
    async fn send(&self, _request: String) -> Result<u32, OpenAIError> {
        unimplemented!()
    }

    #[async_openai_macros::byot(T0 = Clone, T1 = std::fmt::Debug, R = Copy)]
    async fn send_with(&self, _request: String, _context: String) -> Result<u32, OpenAIError> {
        unimplemented!()
    }
}

async fn use_byot(client: &Client) -> Result<i64, OpenAIError> {
    client.send_byot::<u32, i64>(1).await
}

async fn use_byot_with_context(client: &Client) -> Result<i64, OpenAIError> {
    client.send_with_byot::<u32, bool, i64>(1, true).await
}
