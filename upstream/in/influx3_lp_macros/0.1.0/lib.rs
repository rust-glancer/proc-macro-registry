use influx3_lp::Influx3Lp;

#[derive(Influx3Lp)]
#[influx3_lp(table_name = "home")]
pub struct Reading {
    #[influx3_lp(tag)]
    pub room: String,
    pub value: f64,
}
