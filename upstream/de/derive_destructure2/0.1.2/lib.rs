use derive_destructure2::{destructure, remove_trait_impls};

#[derive(destructure, remove_trait_impls)]
pub struct Data {
    pub description: String,
    pub amount: u32,
}

impl Drop for Data {
    fn drop(&mut self) {}
}

pub fn destructure_data(data: Data) -> (String, u32) {
    data.destructure()
}

pub fn remove_data_traits(data: Data) -> String {
    data.remove_trait_impls().description
}

#[derive(remove_trait_impls)]
pub enum Packet<T> {
    End,
    Chunk(T),
    Named { value: T },
}

pub fn open_packet<T>(packet: Packet<T>) -> Option<T> {
    match packet.remove_trait_impls() {
        PacketWithoutTraitImpls::End => None,
        PacketWithoutTraitImpls::Chunk(value) | PacketWithoutTraitImpls::Named { value } => {
            Some(value)
        }
    }
}
