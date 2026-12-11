use cfg_eval::cfg_eval;

#[cfg_eval]
#[cfg_attr(all(), derive(Debug))]
pub struct Settings {
    #[cfg(any())]
    disabled: bool,
    pub count: u32,
}

#[cfg_eval(crate = cfg_eval)]
pub enum Value {
    #[cfg(any())]
    Disabled(u8),
    Number(#[cfg(any())] bool, u8),
    Named {
        value: u8,
    },
}

pub fn settings() -> (Settings, Value) {
    (Settings { count: 1 }, Value::Number(2))
}
