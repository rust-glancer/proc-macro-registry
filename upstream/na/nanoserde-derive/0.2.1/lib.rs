use nanoserde::{
    DeBin as ReadBin, DeJson as ReadJson, DeRon as ReadRon, SerBin as WriteBin,
    SerJson as WriteJson, SerRon as WriteRon,
};

#[derive(Debug, PartialEq, ReadBin, WriteBin, ReadRon, WriteRon)]
pub struct Packet {
    pub id: u8,
    pub mode: u8,
}

#[derive(Debug, PartialEq, ReadJson, WriteJson)]
pub struct JsonPacket {
    #[nserde(rename = "identifier")]
    pub id: u8,
    #[nserde(default_with = "default_mode")]
    pub mode: u8,
}

fn default_mode() -> u8 {
    3
}

#[test]
fn imported_derives_expose_the_serializer_and_parser_traits() {
    let packet = Packet { id: 7, mode: 3 };
    assert_eq!(
        Packet::deserialize_bin(&packet.serialize_bin()).unwrap(),
        packet
    );
    assert_eq!(
        Packet::deserialize_ron(&packet.serialize_ron()).unwrap(),
        packet
    );

    let json = JsonPacket::deserialize_json(r#"{"identifier":7}"#).unwrap();
    assert_eq!(json, JsonPacket { id: 7, mode: 3 });
    assert!(json.serialize_json().contains("\"identifier\""));
}
