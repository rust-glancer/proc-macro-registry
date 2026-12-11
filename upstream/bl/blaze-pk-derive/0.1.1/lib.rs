use blaze_pk::{PacketComponent, PacketComponents};

#[derive(Debug, Hash, PartialEq, Eq, PacketComponent)]
pub enum ApiCommand {
    #[command(target = 0x14)]
    Call,
    #[command(target = 0x15, notify)]
    Notice,
}

#[derive(Debug, Hash, PartialEq, Eq, PacketComponents)]
pub enum Components {
    #[component(target = 0x1)]
    Api(ApiCommand),
}

pub fn decode_command(value: u16, notify: bool) -> Option<ApiCommand> {
    <ApiCommand as blaze_pk::packet::PacketComponent>::from_value(value, notify)
}
