use enum_all_variants::AllVariants;

#[derive(AllVariants)]
pub enum State {
    Ready = 20,
    Waiting,
    Done = 4,
}

#[derive(AllVariants)]
pub enum Never {}

pub fn list() -> (&'static [State], &'static [Never]) {
    (State::all_variants(), Never::all_variants())
}
