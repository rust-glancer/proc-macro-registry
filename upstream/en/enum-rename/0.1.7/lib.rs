use cyberex_macro::EnumRenames;

#[derive(EnumRenames)]
pub enum Mode {
    Basic,
    #[serde(rename = "quick")]
    Fast,
    Count(u32),
}
