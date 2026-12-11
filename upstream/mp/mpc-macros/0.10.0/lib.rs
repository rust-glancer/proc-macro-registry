use mpc_macros::{dump_protocol_tags, new_protocol, op_variants, public};
use std::ops::Add;

pub struct ProtocolInfo {
    pub name: &'static str,
    pub tag: u16,
}

impl ProtocolInfo {
    const fn new(name: &'static str, tag: u16) -> Self {
        Self { name, tag }
    }
}

pub const PROTOCOL: ProtocolInfo = new_protocol!("registry-mpc-editor");
pub const DUMP: () = dump_protocol_tags!();

pub struct Point(i32);

impl Point {
    #[public(all())]
    fn value(&self) -> i32 {
        self.0
    }
}

#[op_variants(owned)]
impl Add<&Point> for Point {
    type Output = Point;

    fn add(self, other: &Point) -> Self::Output {
        Point(self.0 + other.0)
    }
}
