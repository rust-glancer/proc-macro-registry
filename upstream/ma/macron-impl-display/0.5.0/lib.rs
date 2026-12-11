use macron::Display;

#[derive(Display)]
#[display(fmt = "{name} ({length})", length = name.len())]
pub struct Named {
    pub name: String,
}

#[derive(Display)]
pub enum Issue {
    Retry,
    Wrapped(u16),
    #[display = "{value}"]
    Named {
        value: u8,
    },
}

pub fn display(error: Issue) -> String {
    error.to_string()
}
