use pretend::Result;
use pretend_codegen::pretend;

#[pretend]
pub trait Search {
    #[request(method = "GET", path = "/search")]
    async fn search(&self) -> Result<String>;
}

#[pretend(?Send)]
pub trait LocalSearch {
    #[request(method = "GET", path = "/search")]
    async fn search(&self) -> Result<String>;
}

#[pretend]
pub trait BlockingSearch {
    #[request(method = "GET", path = "/search")]
    fn search(&self) -> Result<String>;
}
