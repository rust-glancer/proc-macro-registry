use derive_finite_automaton::{FiniteAutomata, FiniteAutomataConstructor, GetNextResult};

#[derive(FiniteAutomataConstructor)]
#[automaton_mappings([b'a'] => Token::A, [b'b'] => Token::B)]
#[automaton_item_type(u8)]
pub enum Token {
    A,
    B,
}

pub fn advance(
    input: u8,
) -> GetNextResult<Token, <Token as FiniteAutomataConstructor>::FiniteAutomata> {
    Token::new_automaton().get_next(input)
}
