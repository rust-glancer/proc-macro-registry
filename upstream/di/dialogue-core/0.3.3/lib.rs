use dialogue_macro::{Asker, Build, EnumAsker};

#[derive(Asker)]
pub struct Form {
    #[input(prompt = "Name")]
    pub name: String,
    pub ready: bool,
    #[asker(skip)]
    pub hidden: Option<String>,
}

impl Build for Form {
    fn build() -> Self {
        Self::asker().name().ready("Ready?").finish()
    }
}

#[derive(EnumAsker)]
#[asker(default = "Quit")]
pub enum Menu {
    Start(Form),
    Quit,
}

#[derive(Asker)]
pub struct Login {
    #[password(prompt = "Access key")]
    pub key: String,
}
