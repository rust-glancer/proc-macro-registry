use bevy::{app::App, prelude::Resource};
use bevy_fn_plugin::bevy_plugin;

#[derive(Resource)]
struct Title;

#[bevy_plugin]
pub fn TitlePlugin(app: &mut App) {
    app.insert_resource(Title);
}

pub fn app() -> App {
    let mut app = App::new();
    app.add_plugin(TitlePlugin);
    app
}
