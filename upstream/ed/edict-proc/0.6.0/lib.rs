use edict::{system, Component, Relation};

#[derive(Component)]
#[edict(borrow(dyn std::fmt::Display))]
#[edict(on_drop = |_, _, _| {})]
pub struct Tag(pub u32);

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Component)]
#[edict(where T: 'static)]
pub struct Wrapper<T>(pub T);

#[derive(Relation)]
#[edict(exclusive, owned)]
pub struct Owns;

#[derive(Relation)]
#[edict(symmetric, on_target_drop = |_, _, _| {})]
pub struct Links;

#[system]
pub fn step() {}

pub fn facade_apis() {
    let _ = Tag::borrows();
    let _ = Wrapper::<u32>::borrows();
    assert!(Owns::EXCLUSIVE && Owns::OWNED);
    assert!(Links::SYMMETRIC);
    step();
}
