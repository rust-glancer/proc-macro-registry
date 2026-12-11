const LEN: i32 = 5;

#[derive(rs2_prot_macro::Protocol)]
pub enum Packet {
    #[packet(opcode = 2, size = LEN + 1)]
    Ping,
    #[packet(size = -1, opcode = 5)]
    Pong,
}

pub fn describe(packet: &Packet) -> (i32, i32) {
    (packet.opcode(), packet.size())
}
