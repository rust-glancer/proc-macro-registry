use ts_rs::{Config, TS as TypeScript};

const OUTPUT: &str = "generated/";
type Number = u32;

#[derive(TypeScript)]
#[ts(export_to = OUTPUT)]
pub struct Packet {
    #[ts(as = "Number")]
    pub number: String,
    #[ts(type = "string")]
    pub text: String,
    #[ts(optional)]
    pub cached: Option<bool>,
}

#[derive(TypeScript)]
pub enum Kind {
    #[ts(as = "Number")]
    One(u8),
    #[ts(skip)]
    Local,
}

#[derive(TypeScript)]
pub enum Missing {}

#[test]
fn callers_can_use_the_typescript_trait() {
    fn with_ts<T: ts_rs::TS<WithoutGenerics = T, OptionInnerType = T>>() {}

    with_ts::<Packet>();
    with_ts::<Kind>();
    assert!(Kind::IS_ENUM);
    assert!(!Missing::IS_ENUM);
    let cfg = Config::default();
    let _: String = Packet::decl(&cfg);
    assert_eq!(
        Packet::output_path().unwrap().to_str(),
        Some("generated/Packet.ts")
    );
}
