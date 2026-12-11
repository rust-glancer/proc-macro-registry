use mlx_rs::{
    macros::{ModuleParameters, Quantizable},
    nn::Linear,
    quantization::MaybeQuantized,
};

#[derive(ModuleParameters, Quantizable)]
pub struct Layer {
    #[param]
    #[quantizable]
    weights: MaybeQuantized<Linear>,
    pub name: String,
}

#[derive(ModuleParameters)]
pub struct EmptyLayer;

pub fn parameter_count(layer: &EmptyLayer) -> usize {
    mlx_rs::module::ModuleParameters::num_parameters(layer)
}
