extern crate my_hio as hio;

#[my_hio::main(crate = my_hio, mode = "master")]
pub async fn entry() {
    std::future::ready(()).await;
}

#[cfg(test)]
#[my_hio::test(crate = my_hio, core_cnt = 1)]
async fn check_runtime() {
    std::future::ready(()).await;
}

#[hio::main]
pub async fn default_entry() -> usize {
    std::future::ready(1).await
}

pub fn run_default() -> usize {
    default_entry()
}
