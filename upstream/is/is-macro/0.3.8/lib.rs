use is_macro::Is;

#[derive(Debug, Is)]
pub enum Packet {
    #[is(name = "ready")]
    Ready,
    #[is(name = "item")]
    HasItem(String),
}

pub fn item(packet: &Packet) -> Option<&String> {
    if packet.is_item() {
        packet.as_item()
    } else {
        None
    }
}

pub fn take_item(packet: Packet) -> Option<String> {
    packet.item()
}

#[derive(Debug, Is)]
pub enum Update<T: Clone>
where
    T: Send,
{
    Waiting,
    HTTPReply(T, u16),
    Named {
        id: T,
    },
    #[is(name = "value")]
    NewValue(T),
}

#[test]
fn accessors_return_the_fields_in_declaration_order() {
    let mut update = Update::HTTPReply(String::from("ok"), 200);
    let (_, code) = update.as_mut_http_reply().unwrap();
    *code = 201;
    let (_, status): (&String, &u16) = update.as_http_reply().unwrap();
    assert_eq!(*status, 201);
    let _: (String, u16) = update.expect_http_reply();
    assert!(Update::<u8>::Waiting.is_waiting());
    assert!(Update::Named { id: 4u8 }.is_named());
    assert_eq!(Update::NewValue(3u8).value(), Some(3));
}
