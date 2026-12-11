use typle::typle;

#[typle(Tuple for 0..=2)]
pub enum Status {
    Step = typle_variant![0..2],
    Done,
}

pub fn entry() -> Status {
    Status::Step1
}

#[typle(Tuple for 0..=2, never = core::convert::Infallible)]
pub fn all_long<T: Tuple<&str>>(values: T) -> bool {
    typle_all!(i in .. => values[[i]].len() > 5)
}
