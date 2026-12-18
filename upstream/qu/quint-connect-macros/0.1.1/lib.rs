use quint_connect::{Driver, Result, Step};

pub struct Counter;

impl Driver for Counter {
    type State = ();

    fn step(&mut self, step: &Step) -> Result {
        quint_connect::switch!(step { noop => (), _ => () })
    }
}

#[quint_connect::quint_run(spec = "counter.qnt")]
fn trace() -> Counter {
    Counter
}

#[quint_connect::quint_test(spec = "counter.qnt", test = "noopTest")]
fn named_test() -> Counter {
    Counter
}
