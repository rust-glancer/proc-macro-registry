use dst_factory::make_dst_factory;

#[make_dst_factory(pub)]
pub struct User {
    pub age: u32,
    pub name: str,
}

#[make_dst_factory(pub)]
pub struct Packet {
    pub flags: u16,
    pub bytes: [u8],
}

pub fn make_user() -> Box<User> {
    User::build(18, "example")
}
