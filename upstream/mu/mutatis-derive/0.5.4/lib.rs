use mutatis::Mutate;

#[derive(Mutate)]
#[mutatis(mutator_name = CounterStepper, generate = false)]
pub struct Counter {
    #[mutatis(default_mutate)]
    pub value: u32,
    #[mutatis(ignore)]
    pub pinned: bool,
}

#[derive(Mutate)]
pub struct Length {
    pub value: u32,
}

pub fn stepper() -> CounterStepper {
    CounterStepper::new()
}

pub fn length_mutator<M: mutatis::Mutate<u32>>(inner: M) -> LengthMutator<M> {
    LengthMutator::new(inner)
}
