#[tagged_hybrid::hybrid_tagged(tag = "kind", fields = { id: u32 })]
pub enum Event {
    Joined { who: String },
    Left,
}
