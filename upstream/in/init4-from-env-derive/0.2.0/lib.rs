use init4_bin_base::utils::from_env::FromEnv;

#[derive(FromEnv)]
pub struct Config {
    #[from_env(var = "NAME", desc = "label", optional)]
    pub label: Option<String>,
    #[from_env(skip)]
    pub counter: u32,
}
