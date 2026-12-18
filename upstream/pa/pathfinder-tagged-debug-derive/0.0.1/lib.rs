use pathfinder_tagged_debug_derive::TaggedDebug;

pub trait Tagged<T> {
    fn tag(&self) -> Result<&'static str, ()>;
}

#[derive(TaggedDebug)]
pub struct Block {
    pub number: u64,
}

impl Tagged<Block> for Block {
    fn tag(&self) -> Result<&'static str, ()> {
        Ok("block")
    }
}

#[derive(TaggedDebug)]
pub enum State {
    Missing,
    Present { number: u64 },
}

impl Tagged<State> for State {
    fn tag(&self) -> Result<&'static str, ()> {
        match self {
            Self::Missing => Err(()),
            Self::Present { .. } => Ok("block"),
        }
    }
}

pub fn render(state: State) -> String {
    format!("{state:?}")
}

#[derive(TaggedDebug)]
pub struct Coordinates(pub u64, pub u64);

impl Tagged<Self> for Coordinates {
    fn tag(&self) -> Result<&'static str, ()> {
        Ok("coordinates")
    }
}
