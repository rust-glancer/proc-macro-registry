#[cfg(test)]
extern crate snapshot;

#[cfg(test)]
#[snapshot::snapshot]
fn score() -> u32 {
    2
}
