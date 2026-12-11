use hifumi::{app_migrations, version};

#[version("0.2")]
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub port: u16,
}

#[app_migrations("0.2")]
mod actions {
    use hifumi::app::AppMigrationContext;

    #[once("0.2")]
    fn setup(_ctx: &AppMigrationContext<'_>) -> anyhow::Result<()> {
        Ok(())
    }
}

pub fn check() -> (hifumi::TypeMeta, hifumi::app::AppMigrationSet) {
    (Settings::__HIFUMI_META, actions::registry())
}
