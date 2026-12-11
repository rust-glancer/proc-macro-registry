use serde::Deserialize;
use serde_inline_default::serde_inline_default as inline_defaults;

fn default_limit() -> u8 {
    8
}

const DEFAULT_PORT: u16 = 8080;

#[inline_defaults]
#[derive(Deserialize, Debug, PartialEq)]
pub struct Settings {
    #[serde_inline_default(default_limit())]
    pub limit: u8,
}

#[inline_defaults]
#[derive(Deserialize, Debug, PartialEq)]
pub enum Source {
    Network {
        #[serde_inline_default(DEFAULT_PORT)]
        port: u16,
    },
}

#[test]
fn omitted_fields_use_inline_defaults() {
    assert_eq!(
        serde_json::from_str::<Settings>("{}").unwrap(),
        Settings { limit: 8 }
    );
    let source = serde_json::from_str::<Source>(r#"{"Network":{}}"#).unwrap();
    assert_eq!(source, Source::Network { port: 8080 });
}
