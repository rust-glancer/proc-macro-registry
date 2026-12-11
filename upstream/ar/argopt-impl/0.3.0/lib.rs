use argopt::{cmd, cmd_group, subcmd};

#[cmd(verbose)]
pub fn print(#[opt(long)] text: String) {
    println!("{}", text);
}

#[subcmd]
pub fn add(#[opt(short)] files: Vec<String>) {
    println!("{}", files.len());
}

#[subcmd]
pub fn commit(#[opt(short)] message: String) {
    println!("{}", message);
}

#[cmd_group(commands = [add, commit])]
pub fn group() {}
