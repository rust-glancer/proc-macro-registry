use inline_xml::{Tag, Xml, xml, xml_tag};

pub fn nested(child: &str) -> Xml {
    xml!(<label>{child}</label>)
}

pub fn element() -> Tag {
    xml_tag!(<label />)
}

pub fn labelled(count: u32, child: &str) -> Xml {
    xml!(<label role="status" number={count}>{child}</label>)
}
