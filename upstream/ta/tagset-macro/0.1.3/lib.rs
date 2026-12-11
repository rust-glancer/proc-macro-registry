use tagset::tagset;

pub struct Number;
pub struct Text;

#[tagset(Number)]
#[tagset(Text)]
pub struct Entry;
