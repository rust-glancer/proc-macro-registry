use std::future::Future;

#[af_macros::future_boxed]
pub async fn value() -> u32 {
    42
}

#[af_macros::future_boxed_local]
pub async fn local_value() -> u32 {
    let number = std::rc::Rc::new(42);
    std::future::ready(()).await;
    *number
}

mod application {
    #[af_macros::main]
    pub async fn application() {}
}

mod suite {
    #[af_macros::test_main]
    pub fn suite(_context: &mut af_core::test::Context) {}
}
