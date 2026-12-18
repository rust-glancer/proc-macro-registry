use inquiry::Choice;

#[derive(Debug, Clone, Copy, Choice)]
pub enum Theme {
    /// Light theme
    Light,
    /// Dark theme
    Dark,
}

pub fn display(theme: Theme) -> String {
    theme.to_string()
}
