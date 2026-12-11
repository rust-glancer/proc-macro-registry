#[derive(serde::Serialize, laravel_template_engine::TemplateData)]
#[template(key = "greeting", description = "Greeting data", example = preview)]
pub struct Greeting {
    #[template(description = "The name being greeted")]
    #[serde(rename = "displayName")]
    pub name: String,
}

fn preview() -> Greeting {
    Greeting {
        name: "Reader".into(),
    }
}
