use roped::{command::Command, Strand};

#[derive(Strand)]
pub struct Set {
    #[strand(default = default_value())]
    value: u32,
}

impl Command for Set {
    type State = u32;
    type Err = ();

    fn action(self, state: &mut u32) -> Result<(), ()> {
        *state = self.value;
        Ok(())
    }
}

fn default_value() -> u32 {
    1
}
