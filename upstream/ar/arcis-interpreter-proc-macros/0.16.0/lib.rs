use arcis_interpreter_proc_macros::{assert_current_module, encrypted_library};

#[encrypted_library]
mod arcis_library {
    pub const WIDTH: u32 = 7;
}

pub mod scope {
    use super::assert_current_module;

    assert_current_module!(crate::scope);
}
