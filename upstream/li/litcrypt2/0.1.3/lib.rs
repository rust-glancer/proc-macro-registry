extern crate alloc;

use litcrypt2::{lc, lc_env, use_litcrypt};

use_litcrypt!();

pub fn example() -> String {
    lc!(r#"example content"#)
}

pub fn from_environment() -> String {
    lc_env!("LITCRYPT_WITNESS_EXAMPLE")
}
