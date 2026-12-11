#[actori_rt::main]
pub async fn service(value: u32) -> u32 {
    std::future::ready(value).await
}

const _: fn(u32) -> u32 = service;

#[cfg(test)]
#[actori_rt::test]
async fn runtime_case() -> std::io::Result<()> {
    std::future::ready(Ok(())).await
}
