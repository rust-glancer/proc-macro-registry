use v_utils::macros::{
    CompactFormatMap, CompactFormatNamed, ConfigJsonSchema, MyConfigPrimitives,
    OptionalFieldsFromVecStr, ScreamIt, TryParseVariants, VecFieldsFromVecStr, WrapNew, graphemics,
    wrap_err,
};

#[wrap_err]
#[derive(Debug)]
pub struct Failure {
    pub reason: String,
}

#[derive(CompactFormatNamed)]
pub struct Named {
    pub value: u32,
}

#[derive(CompactFormatMap)]
pub struct Map {
    pub count: u32,
}

#[derive(WrapNew)]
pub struct Wrapped(pub String);

#[derive(TryParseVariants)]
pub enum AsValue {
    Number(u32),
    Text(String),
}

#[derive(ScreamIt)]
pub enum Mode {
    ReadOnly,
    ReadWrite,
}

#[derive(OptionalFieldsFromVecStr)]
pub struct Options {
    pub timeout: Option<u64>,
}

#[derive(VecFieldsFromVecStr)]
pub struct Ports {
    pub ports: Vec<u16>,
}

#[derive(ConfigJsonSchema, MyConfigPrimitives)]
pub struct Config {
    pub threshold: u64,
}

pub fn spellings() -> Vec<&'static str> {
    graphemics!(AnyName)
}

pub mod cli {
    use v_utils::macros::{
        ConfigJsonSchema, LiveSettings, MyConfigPrimitives, Settings, SettingsNested,
    };

    #[derive(
        Clone,
        Debug,
        Default,
        serde::Deserialize,
        serde::Serialize,
        ConfigJsonSchema,
        SettingsNested,
    )]
    pub struct Database {
        pub timeout: u32,
    }

    #[derive(
        Clone,
        Debug,
        Default,
        serde::Serialize,
        MyConfigPrimitives,
        ConfigJsonSchema,
        Settings,
        LiveSettings,
    )]
    pub struct Config {
        pub attempts: u32,
        #[settings(flatten)]
        pub database: Database,
        #[settings(skip)]
        pub token: Option<String>,
    }

    pub fn from_flags(flags: SettingsFlags) -> Result<Config, v_utils::__internal::SettingsError> {
        Config::try_build(flags)
    }

    pub fn live_flags(
        flags: SettingsFlags,
    ) -> Result<LiveSettings, v_utils::__internal::SettingsError> {
        LiveSettings::new(flags, std::time::Duration::from_secs(10))
    }
}
