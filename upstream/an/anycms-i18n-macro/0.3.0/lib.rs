pub fn initialize() -> anycms_i18n::I18n {
    anycms_i18n::i18n!("locales", default = "en", fallback = "fr", hot_reload)
}

pub fn translations() -> &'static [(&'static str, &'static str)] {
    anycms_i18n::embed_locales!("locales")
}
