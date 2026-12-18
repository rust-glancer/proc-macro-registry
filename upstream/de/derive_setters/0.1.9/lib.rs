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

#[derive(Default, Setters)]
#[setters(prefix = "apply_", into)]
struct State {
    #[setters(rename = "choose", borrow_self)]
    label: String,
    other: u16,
}

#[derive(Default, Setters)]
#[setters(no_std, into)]
#[setters(generate_delegates(ty = "Container<T>", generics = "<T>", field = "inner"))]
struct Wrapped<T> {
    #[setters(rename = "number")]
    value: T,
}

#[derive(Default)]
struct Container<T> {
    inner: Wrapped<T>,
}

#[test]
fn rename_overrides_the_global_prefix() {
    let mut state = State::default().apply_other(5u8);
    let _: &mut State = state.choose("ready");
    assert_eq!(state.label, "ready");
    let container = Container::<u16>::default().number(2u8);
    assert_eq!(container.inner.value, 2);
}
