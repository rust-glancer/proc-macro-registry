use auto_variants::Variants;

#[derive(Variants)]
pub enum State {
    Open,
    Closed,
    Pending,
}
