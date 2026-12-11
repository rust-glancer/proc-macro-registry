use fluent_templates::{Loader, langid, static_loader};

static_loader! {
    pub static LOCALES = {
        fallback_language: "en",
        locales: "locales",
        core_locales: "base.ftl",
        customise: |bundle| {
            bundle.set_use_isolating(false);
        },
    };
}

pub fn title() -> String {
    LOCALES.lookup(&langid!("en"), "title")
}
