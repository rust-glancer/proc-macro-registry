use double_dot_macro::DoubleStates;

#[derive(Clone, Debug, Eq, PartialEq, Hash, Default, DoubleStates)]
pub enum Mode {
    #[default]
    #[linear(Ready)]
    Waiting,
    #[arbitrary(Waiting, Closed)]
    Ready,
    Closed,
}

pub fn transition() -> Mode {
    Mode::Waiting
        .linear_transition()
        .arbitrary_transition(&Mode::Closed)
}
