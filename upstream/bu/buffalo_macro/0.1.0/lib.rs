#[derive(buffalo::Read, buffalo::Write)]
#[buffalo(size = "dynamic")]
pub struct Record {
    #[buffalo(id = 0, required)]
    pub id: u32,
    #[buffalo(id = 1)]
    pub score: u8,
}
