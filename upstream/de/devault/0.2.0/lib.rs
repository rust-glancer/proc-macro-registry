use devault::Devault;

#[derive(Devault)]
pub struct Retry {
    pub limit: u32,
    #[devault("String::new()", function)]
    pub label: String,
}

#[derive(Devault)]
pub struct Pair(pub u32, #[devault("true")] pub bool);

#[derive(Devault)]
#[devault("Theme::Light")]
pub enum Theme {
    Light,
    Dark,
}

pub fn witness() -> (Retry, Pair, Theme, String) {
    (
        Retry::default(),
        Pair::default(),
        Theme::default(),
        Retry::default_label(),
    )
}
