use ohno::{Error, OhnoCore, enrich_err};

#[ohno::error]
pub struct Failure {
    pub index: usize,
}

#[derive(Error)]
pub struct Custom {
    core: OhnoCore,
}

#[enrich_err("reading index {}", index)]
pub fn read(index: usize) -> Result<(), Failure> {
    Err(Failure::new(index))
}
