pub enum DataType {
    Float,
}

pub struct LayerState {
    pub input: Option<Vec<f32>>,
    pub input_size: usize,
    pub output_size: usize,
    pub width: usize,
    pub activation: Option<fn(f32) -> f32>,
    pub dtype: DataType,
}

pub trait InheritState {
    fn get_mut_layer_state(&mut self) -> &mut LayerState;
    fn get_layer_state(&self) -> &LayerState;
}

pub trait InitializeLayer {
    fn init() -> Self;
}

#[derive(InheritDerive::InheritState)]
pub struct Dense {
    pub layer_state: LayerState,
    pub neurons: Vec<f32>,
}

#[derive(InheritDerive::InheritState)]
pub struct ReLU(pub LayerState);
