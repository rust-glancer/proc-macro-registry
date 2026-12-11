use i18n_embed::fluent::FluentLanguageLoader;
use i18n_embed_fl::fl;

pub fn greeting(loader: &FluentLanguageLoader) -> String {
    fl!(loader, "greeting")
}

pub fn label(loader: &FluentLanguageLoader, customer: &str) -> String {
    fl!(loader, "greeting", "label", customer = customer)
}
