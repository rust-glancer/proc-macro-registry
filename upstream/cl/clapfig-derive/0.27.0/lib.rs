#[derive(clapfig::Schema)]
#[clapfig(name = "my-config", strict = true, rename_all = "kebab-case")]
pub struct Cfg {
    #[clapfig(default = 4, env = "CFG_ROUNDS", rename = "rounds", min = 1, max = 20)]
    pub retry_rounds: u32,
}

#[derive(clapfig::Schema)]
#[clapfig(rename_all = "lowercase")]
pub enum Mode {
    Fast,
    Slow,
}

#[derive(clapfig::Schema, serde::Deserialize)]
#[serde(tag = "kind")]
pub enum Config {
    #[clapfig(rename = "server")]
    #[serde(rename = "server")]
    Server {
        #[clapfig(default = 80)]
        port: u16,
    },
    Offline,
}

pub fn schemas() -> (
    &'static clapfig::static_schema::SchemaStatic,
    std::sync::Arc<clapfig::runtime::Shape>,
) {
    use clapfig::Schema as _;
    (Cfg::STATIC, Mode::shape_arc())
}

pub fn document_root<T: clapfig::DocumentRoot>() {}

pub fn roots() {
    document_root::<Cfg>();
    document_root::<Config>();
}
