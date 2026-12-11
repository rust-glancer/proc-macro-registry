use agsol_borsh_schema::BorshSchema;

#[derive(BorshSchema)]
pub struct Packet<T: Clone> {
    pub value: T,
}

#[derive(BorshSchema)]
pub enum Value {
    Empty,
    Number(u8),
}
