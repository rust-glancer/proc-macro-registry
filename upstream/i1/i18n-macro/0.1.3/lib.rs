i18n_macro::build_match_func!();

pub fn languages() -> &'static [&'static str] {
    _langs()
}

pub fn message(language: &str, field: &str) -> Option<&'static str> {
    _match_message(language, field)
}
