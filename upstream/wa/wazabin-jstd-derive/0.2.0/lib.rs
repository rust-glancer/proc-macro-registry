use jstd::Identifier;

#[derive(Identifier)]
pub struct User(usize);

#[derive(Identifier)]
pub struct Smaller(u32);

pub const USER: User = User::new(17);
pub const SMALLER: Smaller = Smaller::new(17);
