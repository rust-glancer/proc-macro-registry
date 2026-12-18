use llmtoolbox::{tool, Tool};

pub struct Counter(u16);

#[tool]
impl Counter {
    /// Returns the stored counter value.
    #[tool_part]
    pub fn value(&self) -> u16 {
        self.0
    }
}

pub fn check(value: &Counter) -> &[&'static str] {
    <Counter as Tool<u16, std::convert::Infallible>>::function_names(value)
}
