use es_fluent::EsFluent;
use es_fluent_manager_bevy::bevy::prelude::Component;
use es_fluent_manager_bevy::{BevyFluentText, unic_langid::LanguageIdentifier};

es_fluent_manager_dioxus::define_i18n_module!();

#[derive(Clone)]
pub struct Locale;

impl From<&LanguageIdentifier> for Locale {
    fn from(_: &LanguageIdentifier) -> Self {
        Self
    }
}

#[derive(Component, BevyFluentText, Clone, EsFluent)]
pub struct Greeting {
    #[fluent(skip)]
    #[locale]
    pub active: Locale,
}

#[derive(Component, BevyFluentText, Clone, EsFluent)]
pub enum Screen {
    Idle,
    Active {
        #[fluent(skip)]
        #[locale]
        language: Locale,
    },
}

pub fn refresh(screen: &mut Screen, language: &LanguageIdentifier) {
    es_fluent_manager_bevy::RefreshForLocale::refresh_for_locale(screen, language);
}
