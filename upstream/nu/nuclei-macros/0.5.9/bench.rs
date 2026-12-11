#![feature(test)]

extern crate test;

fn setup() -> nuclei::Builder {
    nuclei::Builder::new().worker_threads(0)
}

#[nuclei::bench(builder = "setup")]
async fn measure() {
    std::future::ready(()).await;
}
