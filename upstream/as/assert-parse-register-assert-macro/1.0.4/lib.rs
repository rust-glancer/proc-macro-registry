use assert_parse::register_assert;
use syn::parse::{Parse, ParseStream};
use syn::Ident;

#[derive(Debug)]
pub struct Config(pub Ident);

impl Parse for Config {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        input.parse().map(Self)
    }
}

#[derive(Debug)]
pub struct ConfigError;

impl std::fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("invalid config")
    }
}

impl std::error::Error for ConfigError {}

register_assert!(Config, ConfigError);
