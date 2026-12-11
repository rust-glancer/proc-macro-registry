use futures_net::runtime::Runtime;

#[futures_net::main]
pub async fn serve(port: u16) -> u16 {
    std::future::ready(port).await
}

#[futures_net::test]
async fn check_runtime() {
    std::future::ready(()).await;
}
