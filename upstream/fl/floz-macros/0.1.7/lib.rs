use floz::{ntex, prelude::Context};

#[floz_macros::main]
async fn main() {}

#[floz_macros::channel_gate("private-room.{room_id}")]
pub async fn permit(_ctx: Context, room_id: u32) -> bool {
    room_id != 0
}
