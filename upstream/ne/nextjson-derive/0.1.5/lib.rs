use nextjson::{NsonDeserialize, NsonSchema, NsonSerialize};

#[derive(Debug, PartialEq, NsonSerialize, NsonDeserialize)]
#[njson(rename_all = "camelCase")]
pub struct Packet<T> {
    pub request_id: u64,
    pub body: T,
}

#[derive(Debug, PartialEq, NsonDeserialize)]
#[nextjson(expecting = "a borrowed label")]
pub struct Borrowed<'data> {
    #[serde(borrow)]
    pub label: &'data str,
    #[njson(default = "default_sequence")]
    pub sequence: u32,
}

fn default_sequence() -> u32 {
    12
}

pub fn exercise() -> nextjson::Result<()> {
    let packet = Packet {
        request_id: 3,
        body: String::from("hello"),
    };
    let text = nextjson::to_string(&packet)?;
    let decoded = nextjson::from_str::<Packet<String>>(&text)?;
    assert_eq!(decoded, packet);
    let _schema = <Packet<String> as NsonSchema>::SCHEMA;

    let borrowed = nextjson::from_str::<Borrowed<'_>>(r#"{"label":"ready"}"#)?;
    assert_eq!(borrowed.sequence, 12);
    assert_eq!(borrowed.label, "ready");
    Ok(())
}
