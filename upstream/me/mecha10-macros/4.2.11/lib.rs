use mecha10_core::prelude::{async_trait, Config, ConfigDefaults, Context, Node, NodeImpl, Result};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema, Config, ConfigDefaults)]
#[config(options(path = "camera.yaml", env_prefix = "CAMERA"))]
pub struct Settings {
    #[config(default = 30.0)]
    pub frames_per_second: f32,
}

#[derive(Debug, Node)]
#[node(name = "camera", health_priority = "background")]
pub struct Camera {}

#[async_trait]
impl NodeImpl for Camera {
    type Config = Settings;

    async fn init(_config: Self::Config) -> Result<Self> {
        Ok(Self {})
    }

    async fn run(&mut self, _ctx: &Context) -> Result<()> {
        Ok(())
    }
}
