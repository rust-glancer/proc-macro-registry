use bevy_state::prelude::{States, SubStates};

#[derive(Clone, Debug, Default, Eq, PartialEq, Hash, States)]
pub enum Game {
    #[default]
    Loading,
    Playing,
    Paused,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Hash, SubStates)]
#[source(Game = Game::Playing | Game::Paused)]
pub enum Menu {
    #[default]
    Closed,
    Open,
}

pub fn menu(game: Game) -> Option<Menu> {
    Menu::should_exist(game)
}
