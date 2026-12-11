use derive_base_message::BaseMessage;
use std::collections::HashMap;

pub enum MessageType {
    Human,
    Chat,
}

impl MessageType {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Chat => "chat",
        }
    }
}

struct BaseMessageFields {
    content: String,
    example: bool,
    message_type: MessageType,
    additional_kwargs: HashMap<String, String>,
    response_metadata: HashMap<String, String>,
    id: Option<String>,
    name: Option<String>,
}

pub trait BaseMessage {
    fn content(&self) -> &str;
    fn message_type(&self) -> &MessageType;
    fn is_example(&self) -> bool;
    fn additional_kwargs(&self) -> &HashMap<String, String>;
    fn response_metadata(&self) -> &HashMap<String, String>;
    fn id(&self) -> Option<&str>;
    fn name(&self) -> Option<&str>;
    fn role(&self) -> &str;
}

#[derive(BaseMessage)]
pub struct HumanMessage {
    base: BaseMessageFields,
}

#[derive(BaseMessage)]
pub struct ChatMessage {
    role: String,
    base: BaseMessageFields,
    rank: u32,
}

pub fn messages() -> (HumanMessage, ChatMessage) {
    let mut human = HumanMessage::new("hello");
    human.set_name(Some("reader".into()));
    let mut chat = ChatMessage::new_with_example("hi", true, "assistant".into(), 2);
    chat.set_id(Some("42".into()));
    assert_eq!(human.role(), "human");
    assert_eq!(chat.role(), "assistant");
    assert_eq!(chat.rank, 2);
    (human, chat)
}
