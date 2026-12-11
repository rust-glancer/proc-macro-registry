use shipyard::{Borrow, BorrowInfo, Component, Label, Unique, View, WorldBorrow};

#[derive(Component)]
#[track(Insertion, Modification)]
pub struct Position(pub f32);

#[derive(Unique)]
pub struct Tick(pub u64);

#[derive(Debug, PartialEq, Hash, Clone, Label)]
pub enum Phase {
    Update,
}

#[derive(WorldBorrow, Borrow, BorrowInfo)]
pub struct Views<'world> {
    pub positions: View<'world, Position>,
    #[shipyard(default)]
    pub scratch: Vec<u32>,
}
