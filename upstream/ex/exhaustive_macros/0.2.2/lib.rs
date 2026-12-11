#[derive(Debug, exhaustive::Exhaustive)]
pub struct Settings {
    pub primary: bool,
    pub secondary: bool,
}

#[exhaustive::exhaustive_test(8)]
fn checks_settings(value: Settings) {
    assert_eq!(
        value.primary && value.secondary,
        value.secondary && value.primary
    );
}

#[derive(Debug, exhaustive::Exhaustive)]
pub enum Choice {
    One,
    Two(bool),
    Three { value: bool },
}

#[exhaustive::exhaustive_test]
fn checks_choice(choice: Choice) {
    match choice {
        Choice::One | Choice::Two(_) | Choice::Three { .. } => {}
    }
}
