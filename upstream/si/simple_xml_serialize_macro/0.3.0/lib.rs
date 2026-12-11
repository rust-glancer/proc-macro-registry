use simple_xml_serialize::XMLElement;
use simple_xml_serialize_macro::xml_element;

#[xml_element("report")]
pub struct Report {
    #[sxs_type_attr(rename = "uid")]
    pub id: Option<u64>,
    #[sxs_type_text]
    pub body: String,
}

pub fn xml(report: &Report) -> String {
    XMLElement::from(report).to_string()
}
