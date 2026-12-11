use cuicui_chirp::parse_dsl_impl;
use cuicui_dsl::{BaseDsl, DslBundle, EntityCommands};

#[derive(Default)]
pub struct Tile {
    base: BaseDsl,
    active: bool,
}

impl DslBundle for Tile {
    fn insert(&mut self, commands: &mut EntityCommands) {
        self.base.insert(commands);
    }
}

#[parse_dsl_impl(delegate = base)]
impl Tile {
    pub fn activate(&mut self) {
        self.active = true;
    }
}
