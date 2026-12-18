use lerpable::Lerpable;

#[derive(Clone, Lerpable)]
pub struct Pos {
    pub x: f32,
    #[lerpable(method = "skip")]
    pub label: String,
}

#[derive(Clone, Lerpable)]
pub struct Weight(pub f32);

#[derive(Clone, Lerpable)]
pub enum Mode {
    Low,
    High,
}
