#[macro_use]
extern crate yade;

#[derive(Debug, YadeError)]
pub enum Fault {
    #[display(msg = "bad input {}", _0)]
    Input(String, #[cause] std::io::Error),
    Missing,
}

#[derive(Debug, YadeKind)]
pub enum Kind {
    #[display(msg = "{}", 1)]
    Pair(u16, String),
    #[display(msg = "{}", label)]
    Named {
        label: String,
    },
    Empty,
}

pub fn report(fault: &Fault, kind: &Kind) -> String {
    format!("{fault}: {kind}")
}
