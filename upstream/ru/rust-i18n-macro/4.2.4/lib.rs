use std::borrow::Cow;

rust_i18n::i18n!("locales", fallback = "en");

pub fn locales() -> Vec<Cow<'static, str>> {
    rust_i18n::available_locales!()
}

pub fn welcome(name: &str) -> Cow<'_, str> {
    rust_i18n::_tr!("welcome", locale = "en", user = name)
}

pub fn welcome_quoted(name: &str) -> Cow<'_, str> {
    rust_i18n::_tr!("welcome", "user" => name)
}

pub fn welcome_formal(name: &str) -> Cow<'_, str> {
    rust_i18n::_tr!("Welcome %{name}", "name" = name)
}
