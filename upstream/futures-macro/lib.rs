pub async fn callers() {
    let _: (u8, bool) = futures::join!(async { 0u8 }, async { true });
    let _: Result<(u8, bool), ()> = futures::try_join!(async { Ok(0u8) }, async { Ok(true) });
}
