use deb822_fast::{FromDeb822, FromDeb822Paragraph, Paragraph, ToDeb822, ToDeb822Paragraph};

#[derive(FromDeb822, ToDeb822)]
pub struct Package {
    #[deb822(field = "Name")]
    name: String,
    #[deb822(
        field = "Priority",
        deserialize_with = parse_number,
        serialize_with = print_number,
        single_line
    )]
    priority: std::option::Option<u32>,
}

fn parse_number(input: &str) -> Result<u32, std::num::ParseIntError> {
    input.parse()
}

fn print_number(number: &u32) -> String {
    number.to_string()
}

pub fn roundtrip(paragraph: &mut Paragraph) -> Result<Paragraph, String> {
    let package = Package::from_paragraph(paragraph)?;
    package.update_paragraph(paragraph);
    Ok(package.to_paragraph())
}
