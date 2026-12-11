use fluent_static::{LanguageAware, MessageBundle};

#[fluent_static::message_bundle(resources = [("en.ftl", "en")], default_language = "en")]
struct Messages;

pub fn bundle() -> Option<Messages> {
    let mut messages = Messages::get("en")?;
    messages.set_use_isolating(false);
    let _ = messages.language_id();
    Some(messages)
}
