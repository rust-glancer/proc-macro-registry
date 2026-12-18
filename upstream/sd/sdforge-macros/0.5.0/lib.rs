#[sdforge::forge(name = "warmup", on_start)]
pub async fn warmup() {}

#[sdforge::service_module(prefix = "/auth")]
pub mod auth {}

#[sdforge::forge::log(args, result, level = "warn")]
pub fn count(value: u32) -> u32 {
    value + 1
}

sdforge::test_macro! {
    pub fn sample() -> u32 {
        42
    }
}

pub fn route() -> String {
    apply_prefix("/probe")
}
