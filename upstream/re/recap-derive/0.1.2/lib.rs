use recap::Recap;
use serde::Deserialize;

#[derive(Debug, PartialEq, Deserialize, Recap)]
#[recap(regex = r"^port=(?P<port>[0-9]+)$")]
pub struct Port {
    pub port: u16,
}

#[derive(Debug, PartialEq, Deserialize, Recap)]
#[recap(regex = r"^label=(?P<label>\w+)$")]
pub struct Label<'input> {
    pub label: &'input str,
}

pub fn exercise() -> Result<(), recap::Error> {
    assert!(Port::is_match("port=42"));
    assert_eq!("port=42".parse::<Port>()?, Port { port: 42 });

    let value = String::from("label=hello");
    let parsed = Label::try_from(value.as_str())?;
    assert_eq!(parsed.label, "hello");
    assert!(Label::is_match(&value));
    Ok(())
}
