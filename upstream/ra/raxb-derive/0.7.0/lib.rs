#[derive(raxb::XmlSerialize, raxb::XmlDeserialize)]
#[raxb(root = b"record")]
pub struct Record {
    #[raxb(name = b"ID", ty = "attr")]
    pub id: String,
}
