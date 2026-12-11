use prisma_macros::generate_style_getters;

pub struct Size {
    margin: Option<u32>,
    padding: Option<u16>,
}
pub struct Text {
    font: Option<String>,
}

const PAGE_MARGIN: u32 = 10;

generate_style_getters! {
    Size { margin: u32 => PAGE_MARGIN, padding: u16 => 1, }
    Text { font: String => String::from("sans") }
}
