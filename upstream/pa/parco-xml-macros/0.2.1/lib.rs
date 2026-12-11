use parco_xml::xml;

pub struct Item {
    pub label: String,
}

xml! {
    use Item;
    @ns {}
    Label { (self.label) }
}
