use boolenum::BoolEnum;

#[derive(BoolEnum)]
pub enum Toggle {
    Yes = 3,
    No = 7,
}

#[derive(BoolEnum)]
pub enum Switch {
    False,
    True,
}
