use sen::{handler, sen, Args, CliResult, Router, SenRouter, State};

#[derive(Clone)]
pub struct AppState;
pub struct CreateArgs;

impl sen::FromArgs for CreateArgs {
    fn from_args(_: &[String]) -> Result<Self, sen::CliError> {
        Ok(Self)
    }
}

#[sen(name = "myctl", version = "1.0", about = "CLI")]
pub fn router() -> Router<()> {
    Router::new()
}

#[handler(desc = "Create")]
pub async fn create(_state: State<AppState>, _args: Args<CreateArgs>) -> CliResult<String> {
    Ok(String::from("created"))
}

async fn status(_: State<AppState>) -> CliResult<String> {
    Ok(String::from("ready"))
}

async fn build(_: State<AppState>, _: CreateArgs) -> CliResult<String> {
    Ok(String::from("built"))
}

#[derive(SenRouter)]
#[sen(state = AppState)]
pub enum Commands {
    #[sen(handler = status)]
    Status,
    #[sen(handler = build, desc = "Run build")]
    Build(CreateArgs),
}
