use burn::{
    config::Config,
    module::Module,
    optim::{RecordState, StateSink, StateSource, join_path},
};

#[derive(Config)]
pub struct Training {
    pub epochs: usize,
    #[config(default = 0)]
    pub seed: u64,
    pub log: Option<String>,
}

#[derive(Config)]
pub enum Mode {
    Fast,
    Slow,
}

pub fn training() -> Training {
    Training::new(3).with_seed(2).with_log(Some("train".into()))
}

#[derive(Debug, Module)]
pub struct Model {
    #[module(skip)]
    pub label: String,
    pub bias: f64,
}

pub fn num_params(model: &Model) -> usize {
    model.num_params()
}

#[derive(RecordState)]
pub struct State {
    pub step: u64,
}

pub fn flatten(state: &State, sink: &mut StateSink) {
    state.state_flatten("state", sink);
}

#[derive(Debug, Module)]
pub enum ModelChoice {
    Active(Model),
    Frozen(f64),
}

fn default_module_display<T: burn::module::ModuleDisplayDefault>() {}
const _: fn() = default_module_display::<ModelChoice>;
