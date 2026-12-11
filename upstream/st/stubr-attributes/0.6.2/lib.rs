#[stubr::mock(full_path = "tests/stubs")]
pub fn mock_address() -> String {
    stubr.uri()
}

#[stubr::apps("producer")]
pub async fn app_address() -> String {
    producer.uri()
}

#[stubr::record(port = 12400)]
#[ignore]
fn start_recorder() {
    let _ = recorder;
}
