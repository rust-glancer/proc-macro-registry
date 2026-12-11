use rstest_bdd::Slot;
use rstest_bdd_macros::{DataTable, DataTableRow, ScenarioState, StepArgs};

#[derive(Default, ScenarioState)]
pub struct State {
    pub first: Slot<u32>,
    pub last: Slot<String>,
}

#[derive(StepArgs)]
pub struct Captures {
    pub count: u32,
    pub label: String,
}

#[derive(DataTableRow)]
pub struct Input {
    #[datatable(column = "units", parse_with = number)]
    pub count: u32,
}

fn number(value: &str) -> Result<u32, std::num::ParseIntError> {
    value.parse()
}

#[derive(DataTable)]
#[datatable(row = "Input")]
pub struct Inputs(pub Vec<Input>);

#[cfg(test)]
mod test {
    use rstest_bdd_macros::{given, scenario, then, when};

    #[given("a message")]
    fn message() {}

    #[when(expr = "it arrives")]
    fn arrives() {}

    #[then("it is stored")]
    fn stored() {}

    #[scenario("fixtures/test.feature", name = "Reports", tags = "@fast")]
    fn reports() {}
}
