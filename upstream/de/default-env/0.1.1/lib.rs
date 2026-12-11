const DEFAULT_NAME: &str = "local";

pub const BUILD_NAME: &str =
    default_env::default_env!("RUST_GLANCER_REGISTRY_DEFAULT_ENV_SAMPLE", DEFAULT_NAME);
