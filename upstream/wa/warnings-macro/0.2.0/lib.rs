use warnings::{warning, Warning};

#[warning]
fn missing(name: &str) {
    eprintln!("Missing {name}");
}

pub fn example(name: &str) -> bool {
    missing(name);
    missing::enabled()
}
