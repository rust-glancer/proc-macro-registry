use add_syntax::{append, prepend};

#[prepend(pub)]
fn example() {}

#[append(impl Record { pub fn new() -> Self { Self } })]
pub struct Record;
