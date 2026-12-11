use apcore::ModuleError;

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
pub struct Input {
    pub value: String,
}

#[derive(serde::Serialize, schemars::JsonSchema)]
pub struct Output {
    pub value: String,
}

#[apcore::module(id = "demo.echo", description = "Echo input", readonly = true)]
pub async fn echo(input: Input) -> Result<Output, ModuleError> {
    Ok(Output { value: input.value })
}

pub fn declaration() -> apcore::ModuleDeclaration {
    echo::DECLARATION
}
