pub use nuclei as runtime;

fn setup() -> nuclei::Builder {
    nuclei::Builder::new()
}

#[nuclei::main(crate = "crate::runtime", builder = "setup", threads = 0)]
async fn main() {
    std::future::ready(()).await;
}

#[cfg(test)]
mod tests {
    #[nuclei::test]
    async fn default_runtime() {
        std::future::ready(()).await;
    }

    #[nuclei::test(start_paused = true)]
    async fn paused() {
        std::future::ready(()).await;
    }
}
