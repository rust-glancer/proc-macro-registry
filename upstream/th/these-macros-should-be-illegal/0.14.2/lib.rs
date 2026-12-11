use these_macros_should_be_illegal::{discriminated_str, disctr, enum_cycle};

#[enum_cycle(pub next)]
pub enum Phase {
    Start = 2,
    Middle = 4,
    End = 8,
}

#[discriminated_str(kind)]
pub enum Token {
    Ident(String) = "ident",
    Meta { flags: u8 } = "meta",
    End = "end",
}

#[disctr(kind)]
pub enum Mark {
    End = "end",
}

pub const START: Phase = Phase::End.next();

pub fn kind() -> &'static str {
    Token!("ident", String::from("example")).kind()
}
