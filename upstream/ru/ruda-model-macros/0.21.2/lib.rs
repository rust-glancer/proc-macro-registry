use ruda_model::Tensor;
use ruda_model::config::Config;
use ruda_model::module::{Module, Param};
use ruda_model::record::Record;
use ruda_model::tensor::backend::Backend;

#[derive(Config, Debug)]
pub struct LayerConfig {
    pub channels: usize,
    #[config(default = 1)]
    pub stride: usize,
    pub groups: Option<usize>,
}

#[derive(Module, Clone, Debug)]
pub struct Constant {
    scale: f32,
}

#[derive(Module, Debug)]
pub struct Model<B: Backend> {
    weight: Param<Tensor<B, 2>>,
    #[module(skip)]
    cache: String,
}

#[derive(Record)]
pub struct StepRecord {
    pub step: u32,
}
