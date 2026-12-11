use litcrypt::{lc, use_litcrypt};

use_litcrypt!();

pub fn example() -> String {
    lc!("an example")
}
