pub mod specs {
    #[leanfran::exported("Checks.positive")]
    pub fn positive(value: u32) -> bool {
        value > 0
    }
}

#[leanfran::model(requires = specs::positive, check = false)]
pub fn load(value: u32) -> u32 {
    value
}

#[leanfran::opaque(check = false)]
pub fn read() -> u32 {
    1
}

#[derive(Clone, leanfran::Model)]
pub struct Amount(pub u32);

leanfran::lean! {
    pub mod prices;
    r#"
    def total : UInt32 := 1
    "#
}
