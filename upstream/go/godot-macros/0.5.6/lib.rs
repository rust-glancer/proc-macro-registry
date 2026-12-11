use godot::prelude::*;

#[derive(Clone, GodotConvert, Var, Export)]
#[godot(transparent)]
pub struct Counter(pub i64);

#[derive(Clone, GodotConvert, Var, Export)]
#[godot(via = GString)]
pub enum Label {
    Open,
    Closed,
}

#[derive(Clone, GodotConvert)]
#[godot(via = i64)]
pub enum Choice {
    Yes,
    No,
}

pub fn via(value: &Counter) -> i64 {
    value.to_godot()
}

fn exportable<T: godot::register::property::Export>() {}
const _: fn() = exportable::<Counter>;
const _: fn() = exportable::<Label>;

#[derive(GodotClass)]
#[class(base = Node, init)]
pub struct Player {
    base: Base<Node>,
    #[var(pub)]
    #[init(val = 100)]
    health: i64,
}

pub fn update_health(player: &mut Player, health: i64) -> i64 {
    player.set_health(health);
    player.get_health()
}
