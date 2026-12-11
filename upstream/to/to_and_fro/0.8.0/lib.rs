use to_and_fro::ToAndFro;

#[derive(ToAndFro)]
#[default("Unknown")]
#[serde]
pub enum Mode {
    #[rename("quick")]
    #[alias("fast")]
    Fast,
    Idle,
    #[reject]
    Internal,
    Unknown,
}

pub fn modes() -> [Mode; 4] {
    Mode::list()
}

pub fn parse(value: &str) -> anyhow::Result<Mode> {
    value.parse()
}
