use std::future::ready;

#[karmaio::main]
async fn main() {
    let _ = karmaio::join!(ready(1));
    let _ = karmaio::try_join!(ready(Ok::<_, std::io::Error>(2)));
    let _ = karmaio::select! { value = ready(3) => value };
}

#[karmaio::test]
async fn checks() {}
