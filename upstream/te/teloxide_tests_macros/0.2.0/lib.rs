use teloxide::types::ChatId;

#[derive(teloxide_tests_macros::Changeable)]
pub struct Message {
    pub chat: ChatId,
    pub text: String,
    pub caption: Option<String>,
}
