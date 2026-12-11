use cubing::{
    alg::{Alg, Move},
    parse_alg, parse_move,
};

pub fn algorithm() -> &'static Alg {
    parse_alg!("R U R2")
}

pub fn movement() -> &'static Move {
    parse_move!("3Rw2")
}
