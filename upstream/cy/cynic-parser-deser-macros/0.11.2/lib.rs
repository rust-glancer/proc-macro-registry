use cynic_parser_deser::{DeserValue, Error, ValueDeserialize};

fn parse_limit(value: DeserValue<'_>) -> Result<u32, Error> {
    u32::deserialize(value)
}

fn default_limit() -> u32 {
    10
}

#[derive(ValueDeserialize)]
pub struct Filter {
    #[deser(default = default_limit(), with = parse_limit)]
    pub limit: u32,
}
