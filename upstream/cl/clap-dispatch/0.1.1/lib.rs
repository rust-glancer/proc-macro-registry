use clap_dispatch::clap_dispatch;

#[clap_dispatch(fn run(self, input: &str) -> usize)]
pub enum Command {
    Bytes(Bytes),
    Characters(Characters),
}

pub struct Bytes;
pub struct Characters;

impl Run for Bytes {
    fn run(self, input: &str) -> usize {
        input.len()
    }
}

impl Run for Characters {
    fn run(self, input: &str) -> usize {
        input.chars().count()
    }
}

pub fn run_command(command: Command, input: &str) -> usize {
    command.run(input)
}

#[clap_dispatch(fn sort(&mut self, input: &mut [i32]))]
pub enum SortCommand {
    Ascending(Ascending),
}

pub struct Ascending;

impl Sort for Ascending {
    fn sort(&mut self, input: &mut [i32]) {
        input.sort();
    }
}
