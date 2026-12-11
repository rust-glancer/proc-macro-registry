extern crate enum_coder;

use enum_coder::enum_coder;

enum_coder! {
    pub enum Command {
        Push(u8),
        Stop,
    }

    #[generate_list]
    pub fn commands(value: u8) -> Vec<Command> {
        Push(value);
        Stop();
    }
}
