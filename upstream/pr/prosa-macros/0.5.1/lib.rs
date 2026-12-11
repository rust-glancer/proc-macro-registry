use prosa::core::adaptor::Adaptor;
use prosa::core::proc::{ProcBusParam, proc, proc_settings};
use prosa::core::settings::settings;
use prosa::io::io;
use prosa_macros::tvf;
use prosa_utils::msg::simple_string_tvf::SimpleStringTvf;
use serde::{Deserialize, Serialize};

#[derive(Adaptor)]
pub struct Worker<T>(T);

#[settings]
#[derive(Default, Serialize, Deserialize)]
pub struct Global {
    pub retries: u32,
}

#[proc_settings]
#[derive(Default, Serialize, Deserialize)]
pub struct Config {
    pub retries: u32,
}

#[proc(settings = Config, queue_size = 32)]
pub struct Processor {}

#[io]
pub struct Connection<IO> {
    counter: u32,
}

pub fn message(amount: i64, count: i32) -> SimpleStringTvf {
    tvf!(SimpleStringTvf { 1 => amount as Signed, 2 => count as Signed })
}
