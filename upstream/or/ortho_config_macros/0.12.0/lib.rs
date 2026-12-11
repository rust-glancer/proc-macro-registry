use clap::{Parser, Subcommand};
use ortho_config::{
    OrthoConfig, OrthoConfigSubcommandDocs, RequiredConfigSchema, SelectedSubcommandMerge,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, RequiredConfigSchema)]
pub struct Network {
    pub host: String,
}

#[derive(Debug, Default, Deserialize, Serialize, Parser, OrthoConfig)]
#[command(name = "serve")]
#[ortho_config(prefix = "APP_")]
pub struct ServeArgs {
    #[arg(long, default_value_t = default_port())]
    #[ortho_config(cli_default_as_absent)]
    pub port: u16,
}

fn default_port() -> u16 {
    8080
}

#[derive(Debug, Subcommand, OrthoConfigSubcommandDocs, SelectedSubcommandMerge)]
pub enum Action {
    #[command(name = "serve")]
    #[ortho_subcommand(with_matches)]
    Serve(ServeArgs),
}
