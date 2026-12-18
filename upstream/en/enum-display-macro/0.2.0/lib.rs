use enum_display::EnumDisplay;

#[derive(EnumDisplay)]
pub enum Choice {
    Ready,
    #[display(format = "{variant}: {name}")]
    Named {
        name: String,
    },
    #[display("Code {0}")]
    Code(u8),
}

#[derive(EnumDisplay)]
#[enum_display(case = "Snake")]
pub enum Status {
    InProgress,
}

pub fn print(choice: Choice) -> (String, String) {
    (choice.to_string(), Status::InProgress.to_string())
}
