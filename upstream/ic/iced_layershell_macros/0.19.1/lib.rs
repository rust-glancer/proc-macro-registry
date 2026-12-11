#[iced_layershell::to_layer_message]
pub enum Message {
    Refresh { index: usize },
}

#[iced_layershell::to_layer_message(multi)]
pub enum MultiMessage {
    Refresh,
}

pub fn as_action(
    message: Message,
) -> Result<iced_layershell::actions::LayerShellCustomActionWithId, Message> {
    message.try_into()
}
