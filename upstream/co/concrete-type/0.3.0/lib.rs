use concrete_type::{Concrete, ConcreteConfig};

mod engines {
    pub struct Local;
    pub struct Remote;
}

#[derive(Concrete)]
pub enum Engine {
    #[concrete = "crate::engines::Local"]
    Local,
    #[concrete = "crate::engines::Remote"]
    Remote,
}

#[derive(ConcreteConfig)]
pub enum EngineConfig {
    #[concrete = "crate::engines::Local"]
    Local(LocalSettings),
    #[concrete = "crate::engines::Remote"]
    Remote,
}

pub struct LocalSettings;

pub fn use_engine(engine: Engine, settings: &EngineConfig) -> bool {
    engine!(engine; Implementation => {
        core::mem::size_of::<Implementation>() == 0
    }) && (settings.config().is::<LocalSettings>() || settings.config().is::<()>())
}
