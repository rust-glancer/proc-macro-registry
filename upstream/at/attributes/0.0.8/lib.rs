use rusty_interaction::handler::InteractionHandler;
use rusty_interaction::types::interaction::{
    Context, InteractionResponse, InteractionResponseType,
};

#[attributes::component_handler]
pub async fn component(context: Context) -> InteractionResponse {
    let _ = context;
    InteractionResponse::new(InteractionResponseType::Pong, None)
}

#[attributes::slash_command]
pub async fn slash(handler: &InteractionHandler, context: Context) -> InteractionResponse {
    let _ = (handler, context);
    InteractionResponse::new(InteractionResponseType::Pong, None)
}

#[attributes::slash_command_test]
pub async fn test_callback(context: Context) -> InteractionResponse {
    let _ = context;
    InteractionResponse::new(InteractionResponseType::Pong, None)
}
