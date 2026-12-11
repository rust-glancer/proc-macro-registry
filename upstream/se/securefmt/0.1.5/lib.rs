#[derive(securefmt::Debug)]
pub struct Record {
    pub index: u16,
    #[sensitive]
    pub token: String,
}

#[derive(securefmt::Debug)]
pub enum Stage {
    Open = 2,
    Closed,
}
