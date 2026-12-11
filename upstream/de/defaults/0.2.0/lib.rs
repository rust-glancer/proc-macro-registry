use defaults::Defaults;

#[derive(Defaults)]
pub struct Retry {
    #[def = "3 + 1"]
    pub attempts: u32,
    pub label: String,
}

#[derive(Defaults)]
pub struct Delay(pub u32, #[def = "true"] pub bool);

#[derive(Defaults)]
pub struct Flag;

#[derive(Defaults)]
#[def = "Colored(7)"]
pub enum Theme {
    Plain,
    Colored(u8),
}

pub fn witness() -> (Retry, Delay, Flag, Theme) {
    (
        Retry::default(),
        Delay::default(),
        Flag::default(),
        Theme::default(),
    )
}
