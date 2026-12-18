use flutter_rust_bridge::frb;

pub mod frb_generated {
    #[derive(Default)]
    pub struct BaseRustState;
}

#[frb(ui_state)]
#[derive(Default)]
pub struct ViewModel {
    pub count: usize,
}

#[frb(external)]
pub struct External;

pub fn reset(view: &mut ViewModel) {
    view.set_base_state(frb_generated::BaseRustState);
}
