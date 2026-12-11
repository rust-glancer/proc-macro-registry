#![allow(dead_code)]

use derive_setters::Setters;

#[derive(Setters, Default)]
#[setters(prefix = "with_", into, strip_option)]
struct Settings<T> {
    label: Option<String>,
    #[setters(into = false, borrow_self)]
    state: T,
    #[setters(bool)]
    enabled: Option<bool>,
    #[setters(skip)]
    untouched: u64,
}

#[derive(Setters, Default)]
#[setters(generate_private = false)]
struct Selective {
    pub public: u8,
    private: u8,
    #[setters(generate)]
    selected: u8,
    #[setters(generate, skip)]
    skipped: u8,
}

fn check() {
    let mut settings = Settings::<u8>::default().with_label("ready").with_enabled();
    let _: &mut Settings<u8> = settings.with_state(3);
    let _: Selective = Selective::default().public(1).selected(2);
}
