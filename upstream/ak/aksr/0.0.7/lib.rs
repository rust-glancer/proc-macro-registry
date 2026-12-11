use aksr::Builder;

#[derive(Builder, Default)]
pub struct Config {
    limit: u32,
    name: String,
    #[args(extend = true)]
    ports: Vec<u16>,
    #[args(setter = false, visibility = "pub(crate)", except(into))]
    admin: String,
}

#[derive(Builder, Default)]
pub struct Label {
    #[args(alias = "label")]
    name: String,
}

pub fn build() -> (Config, String) {
    let mut config = Config::default()
        .with_limit(4)
        .with_name("sample")
        .with_ports(&[8000])
        .with_ports_extend(&[8001]);
    let _: &str = config.admin();
    let name = config.take_name();
    let _: String = Label::default().with_label("result").into_label();
    (config, name)
}
