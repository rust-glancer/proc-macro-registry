#[derive(Default, factoryizer::Factory)]
pub struct Settings {
    pub label: String,
    #[skip]
    pub id: u16,
}
