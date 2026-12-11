#[derive(miwa::derive::ExtensionConfig)]
#[config(prefix = "store")]
pub struct StoreConfig;

use miwa::core::{Extension, MiwaResult};

pub struct Store;

#[async_trait::async_trait]
impl Extension for Store {
    async fn start(&self) -> MiwaResult<()> {
        Ok(())
    }

    async fn shutdown(&self) -> MiwaResult<()> {
        Ok(())
    }
}

pub struct Repository;

#[miwa::derive::extension(name = "Store", provides(Repository))]
pub async fn store() -> MiwaResult<Store> {
    Ok(Store)
}
