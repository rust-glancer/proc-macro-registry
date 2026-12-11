use rtlola_interpreter_macros::{CompositFactory, ValueFactory, VerdictFactory};

#[derive(ValueFactory)]
pub struct Record {
    #[factory(custom_name = voltage)]
    pub volts: i64,
}

#[derive(CompositFactory)]
pub struct Sample {
    pub primary: Record,
    pub secondary: Record,
}

#[derive(VerdictFactory)]
pub struct Verdict {
    pub amplitude: i64,
}
