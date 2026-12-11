use tinyrick_macros::{default_task, task};

#[task]
pub fn build() {}

#[default_task]
pub fn all() {
    build();
}
