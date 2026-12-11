use bevy_dogoap::prelude::{
    Action, ActionComponent, Compare, Datum, DatumComponent, EnumComponent, EnumDatum, Mutator,
    MutatorTrait, Precondition,
};

#[derive(ActionComponent)]
pub struct MoveAction;

#[derive(DatumComponent)]
pub struct Stock(i64);

#[derive(Clone, Copy, EnumDatum)]
pub enum Location {
    Home = 3,
    Work = 4,
}

#[derive(EnumComponent)]
pub struct LocationState(Location);
