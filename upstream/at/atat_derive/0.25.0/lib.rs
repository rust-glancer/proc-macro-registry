use atat::atat_derive::{AtatCmd, AtatEnum, AtatResp, AtatUrc};

#[derive(Clone, AtatResp)]
pub struct Reading {
    #[at_arg(position = 0)]
    pub level: u8,
}

#[derive(Clone, AtatCmd)]
#[at_cmd("+READ?", Reading, timeout_ms = 1500, attempts = 2)]
pub struct GetReading;

#[derive(Clone, AtatUrc)]
pub enum Notice {
    #[at_urc(b"+READY")]
    Ready,
    #[at_urc("+READ")]
    Reading(Reading),
}

#[derive(AtatEnum)]
#[at_enum(u16)]
pub enum Mode {
    #[at_arg(default, value = 0)]
    Idle,
    #[at_arg(value = 4)]
    Active,
}
