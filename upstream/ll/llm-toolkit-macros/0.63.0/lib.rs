use llm_toolkit::prompt::ToPrompt as _;
use llm_toolkit::{ToPrompt, ToPromptFor, ToPromptSet, TypeMarker};
use serde::Serialize;

#[derive(Serialize)]
pub struct Audience {
    pub name: String,
}

#[derive(Default, Serialize, ToPrompt, ToPromptFor, TypeMarker)]
#[prompt_for(target = "Audience", template = "{{ target.name }}")]
pub struct Prompt {
    pub name: String,
}

#[derive(Serialize, ToPromptSet)]
#[prompt_for(name = "brief", template = "{{name}}")]
pub struct PromptSet {
    pub name: String,
}

pub fn examples() -> String {
    llm_toolkit::examples_section!(Prompt)
}

#[llm_toolkit::define_intent]
#[intent(prompt = "{{input}}", extractor_tag = "intent")]
#[derive(Debug)]
pub enum Choice {
    Accept,
    Decline,
}

impl std::str::FromStr for Choice {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Accept" => Ok(Self::Accept),
            "Decline" => Ok(Self::Decline),
            _ => Err("unknown choice"),
        }
    }
}

pub fn extract(text: &str) -> Result<Choice, llm_toolkit::intent::IntentExtractionError> {
    llm_toolkit::intent::IntentExtractor::extract_intent(&ChoiceExtractor, text)
}
