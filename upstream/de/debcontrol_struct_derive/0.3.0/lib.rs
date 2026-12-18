use debcontrol::{Field, Paragraph};
use debcontrol_struct::DebControl;

#[derive(DebControl)]
pub struct Metadata {
    pub package_name: String,
    pub architecture: String,
    pub description: Option<String>,
}

pub fn parse(paragraph: &Paragraph) -> Result<Metadata, &'static str> {
    Metadata::from_paragraph(paragraph)
}

pub fn write(metadata: &Metadata) -> Paragraph {
    metadata.to_paragraph()
}
