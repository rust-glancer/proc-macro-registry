use temp_env_vars::temp_env_vars;

#[temp_env_vars]
#[inline]
pub fn run() -> u32 {
    1
}

#[temp_env_vars]
pub async fn run_async() -> Result<(), ()> {
    std::future::ready(Ok(())).await
}
