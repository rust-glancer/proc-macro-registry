#[actix_cloud::main]
pub async fn start() -> std::io::Result<()> {
    Ok(())
}

pub fn locale() -> actix_cloud::i18n::Locale {
    actix_cloud::i18n::Locale::new("en-US").add_locale(actix_cloud::i18n::i18n!("locales"))
}
