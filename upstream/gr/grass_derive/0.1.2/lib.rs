use grass_derive::{ConfigDescription, Namespace, ScheduleSet, StageEnum};
use serde::{Deserialize, Serialize};

#[derive(Namespace)]
pub struct Simulation;

#[derive(Clone, Copy, Debug, ScheduleSet)]
pub enum Schedule {
    Start,
    Finish,
}

#[derive(StageEnum)]
pub enum Stage {
    #[stage("parse")]
    Parse,
    #[stage("write")]
    Write,
}

#[derive(ConfigDescription, Default, Deserialize, Serialize)]
pub enum Mode {
    #[default]
    Standard,
    #[serde(rename = "turbo")]
    Fast,
}

#[derive(ConfigDescription, Default, Deserialize, Serialize)]
#[config_description(section = "probe")]
pub struct Config {
    #[serde(default)]
    mode: Mode,
}
