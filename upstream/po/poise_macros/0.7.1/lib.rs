type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, (), Error>;

#[poise::command(slash_command)]
pub async fn ping(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

#[derive(poise::ChoiceParameter)]
pub enum Mode {
    #[name = "Fast"]
    Quick,
    Slow,
}

#[derive(poise::Modal)]
pub struct Question {
    #[placeholder = "Type here"]
    #[paragraph]
    pub body: String,
}
