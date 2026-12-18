use pso_protocol_derive::Entity;

#[derive(Entity)]
pub struct Thing {
    #[pso(id_seed)]
    pub seed: u32,
    #[pso(body, id_body)]
    pub data: Vec<u64>,
    #[pso(body)]
    pub count: u16,
    #[pso(owner)]
    pub owner: u32,
    #[pso(skip)]
    pub scratch: u8,
}
