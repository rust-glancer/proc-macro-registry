use standout::cli::GroupBuilder;

#[derive(serde::Serialize, serde::Deserialize, standout::ContractSurface)]
#[contract(schema_version = 2)]
pub struct Reply(u32);

#[derive(serde::Serialize, standout::Tabular, standout::TabularRow)]
pub struct Record {
    #[col(width = 12, header = "Total")]
    pub count: u32,
    #[col(skip)]
    pub hidden: bool,
}

#[derive(standout::Seekable)]
pub struct Searchable {
    #[seek(ty = "String", rename = "title")]
    pub display: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, standout::QuestionnaireChoices)]
pub enum Mode {
    #[question(rename = "fast")]
    Fast,
    #[question(rename = "full")]
    Full,
}

#[derive(standout::Questionnaire)]
#[question(id = "profile")]
pub struct Profile {
    /// Title displayed for the account.
    #[question(id = "title", default = "guest")]
    pub name: String,
}

pub mod handlers {
    #[standout::handler]
    pub fn show(#[flag] verbose: bool) -> Result<bool, anyhow::Error> {
        Ok(verbose)
    }
}

#[derive(standout::cli::Dispatch)]
#[dispatch(handlers = handlers)]
pub enum Command {
    #[dispatch(pure)]
    Show,
}

pub fn register(builder: GroupBuilder) -> GroupBuilder {
    Command::dispatch_config()(builder)
}

pub fn resources() {
    let _ = standout::embed_templates!("templates");
    let _ = standout::embed_styles!("styles");
}
