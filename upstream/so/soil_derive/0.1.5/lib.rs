use soil_core::AtomData;
use soil_derive::AtomData;

#[derive(AtomData)]
pub struct Thermal {
    #[forward]
    pub temperature: Vec<f64>,
    #[reverse]
    #[zero]
    pub heat_flux: Vec<[f64; 3]>,
}

pub fn communication_sizes(value: &Thermal) -> (usize, usize) {
    (value.forward_comm_size(), value.reverse_comm_size())
}
