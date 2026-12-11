use fluxer_rs::high_level::command_handler::CommandHandler;
use fluxer_rs::{command, register_commands};

#[command(Daily)]
async fn daily(_api: &FluxerApiHandler, _feedback: &CommandFeedback) {
    Ok(())
}

pub fn register(mut handler: CommandHandler) {
    register_commands!(handler, [{"daily", Daily}]);
}
