use i18n_embed::fluent::{fluent_language_loader, FluentLanguageLoader};
use i18n_embed::gettext::{gettext_language_loader, GettextLanguageLoader};

pub fn fluent() -> FluentLanguageLoader {
    fluent_language_loader!()
}

pub fn gettext() -> GettextLanguageLoader {
    gettext_language_loader!()
}
