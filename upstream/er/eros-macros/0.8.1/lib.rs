use eros::{context, eager_context};

#[context("loading {}", name)]
pub fn load(name: &str) -> eros::Result<()> {
    Err(eros::error!("failed to load"))
}

pub struct Reader;

impl Reader {
    #[eager_context]
    pub async fn load(&self, #[fmt("{}")] name: &str) -> eros::Result<()> {
        Err(eros::error!("failed to load {name}"))
    }
}
