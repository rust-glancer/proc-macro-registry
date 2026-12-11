use fp_bindgen::prelude::*;

#[derive(Serializable)]
pub struct Payload {
    pub amount: u32,
}

fp_import! {
    fn add(value: u32) -> u32;
}

fp_export! {
    fn store(value: u32);
}

pub fn protocol_bindings(config: BindingConfig) {
    fp_bindgen!(config);
}

mod protocol {
    #[fp_bindgen_support::fp_export_signature]
    fn get(value: u32) -> u32;
}

#[fp_bindgen_support::fp_export_impl(protocol)]
pub fn get(value: u32) -> u32 {
    value
}
