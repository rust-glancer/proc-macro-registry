batbox_i18n::gen!(mod translations: "translations.toml");

pub fn label() -> &'static str {
    translations::get_or_en("en").hello()
}
