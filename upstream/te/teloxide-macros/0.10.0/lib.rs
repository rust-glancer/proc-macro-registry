use teloxide::types::BotCommand;
use teloxide::utils::command::{BotCommands, CommandDescriptions, ParseError};

#[derive(BotCommands)]
#[command(rename_rule = "lowercase", parse_with = "split", separator = "|")]
pub enum Command {
    Start,
    Add(u8, u16),
    #[command(parse_with = parse_num, hide, aliases = ["count"])]
    Num(u8),
}

fn parse_num(value: String) -> Result<(u8,), ParseError> {
    value
        .parse::<u8>()
        .map(|number| (number,))
        .map_err(|error| ParseError::IncorrectFormat(error.into()))
}

pub fn parse(text: &str) -> Result<Command, ParseError> {
    Command::parse(text, "example_bot")
}

pub fn descriptions() -> CommandDescriptions<'static> {
    Command::descriptions()
}

pub fn commands() -> Vec<BotCommand> {
    Command::bot_commands()
}
