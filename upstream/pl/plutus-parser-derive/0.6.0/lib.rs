use plutus_parser::{AsPlutus, PlutusData};

#[derive(AsPlutus)]
#[variant = 9]
pub struct Metric {
    pub count: u64,
}

#[derive(AsPlutus)]
pub enum Flag {
    #[variant = 1]
    Off,
    #[variant = 10]
    On,
}

pub fn data(metric: Metric) -> PlutusData {
    metric.to_plutus()
}
