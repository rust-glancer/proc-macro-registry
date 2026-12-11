use alkahest::{alkahest, Deserialize, Formula, Serialize, SerializeRef};

#[derive(Formula, Serialize, SerializeRef, Deserialize)]
pub struct Wire {
    pub id: u32,
    pub code: u16,
}

#[alkahest(Serialize<Wire>)]
pub struct Header {
    pub id: u32,
    pub code: u16,
}
