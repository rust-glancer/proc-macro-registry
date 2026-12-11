pub trait Effect {
    fn derive(&self, key: &str, param: &str) -> Self;
    fn param_list() -> &'static [&'static str];
}

#[derive(Clone, kson_effect_param_macro::Effect)]
pub struct Delay {
    pub time: u32,
    pub mix: f32,
}

#[derive(kson_effect_param_macro::Effect)]
pub enum Effects {
    Delay(Delay),
}

pub fn adjusted(effect: &Effects) -> Effects {
    effect.derive("time", "100")
}
