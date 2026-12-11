#[derive(svod_macros::PatternEnum)]
pub enum Op {
    Noop,
    Reset,
}

#[derive(svod_tensor::nn::Module)]
pub struct Weights {
    #[module(key = "weight")]
    pub value: svod_tensor::Tensor,
}
