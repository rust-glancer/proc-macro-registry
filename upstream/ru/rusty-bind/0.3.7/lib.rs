use rusty_bind::binding_wrapper;

#[binding_wrapper(source = "bindings.rs")]
mod placeholder {}

pub fn example() -> ForeignBinding {
    ForeignBinding
}
