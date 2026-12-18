use static_automata::Validate;

mod grammar {
    pub const fn validate_str(input: &str) -> bool {
        validate_bytes(input.as_bytes())
    }

    pub const fn validate_bytes(input: &[u8]) -> bool {
        !input.is_empty()
    }
}

#[derive(Validate)]
#[automaton(crate::grammar)]
pub struct Tag;
