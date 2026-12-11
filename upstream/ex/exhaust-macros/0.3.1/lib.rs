use exhaust::Exhaust;

#[derive(Exhaust)]
pub struct Flag(bool);

#[derive(Clone, Debug, Exhaust)]
#[exhaust(factory_is_self)]
pub enum Level {
    Low,
    High,
}

pub fn flags() -> impl Iterator<Item = Flag> {
    Flag::exhaust()
}

pub fn levels() -> impl Iterator<Item = Level> {
    Level::exhaust_factories()
}
