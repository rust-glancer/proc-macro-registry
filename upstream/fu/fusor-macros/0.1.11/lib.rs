use fusor::{FromInputs, Inputs, JsInputs, Signal};

#[derive(FromInputs)]
pub struct Counter {
    #[input]
    pub initial: u32,
    #[input(default = 1)]
    pub step: u32,
    #[local(init = false)]
    pub dirty: bool,
}

#[derive(JsInputs)]
pub struct Panel {
    #[js]
    pub label: Signal<String>,
    pub dirty: Signal<bool>,
}

pub fn build_counter() -> CounterInputs {
    CounterInputs::builder().initial(4).build()
}

#[derive(Inputs)]
pub struct Step {
    #[input(default = 2)]
    pub stride: u32,
    bounds: Option<u32>,
}

pub fn build_step() -> Step {
    Step::builder().stride(4).build()
}
