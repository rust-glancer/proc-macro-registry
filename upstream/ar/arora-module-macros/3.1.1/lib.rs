#[arora_module::module(
    id = "7c0a1b2c-3d4e-4f50-8a6b-000000000100",
    name = "math",
    version = "0.1.0"
)]
pub mod math {
    #[export(id = "7c0a1b2c-3d4e-4f50-8a6b-000000000010")]
    pub fn sum(#[param(id = "7c0a1b2c-3d4e-4f50-8a6b-000000000011")] x: u32) -> u32 {
        x + 2
    }
}

pub mod storage {
    #[arora_module::export(id = "7c0a1b2c-3d4e-4f50-8a6b-000000000020")]
    pub fn clear() {}

    arora_module::declare_module! {
        id = "7c0a1b2c-3d4e-4f50-8a6b-000000000200",
        name = "storage",
        version = "0.1.0",
        exports = [clear],
    }
}
