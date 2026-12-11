use topcoat::font::{Font, FontDisplay, FontFace, font, font_face};

const FAMILY: &str = "Witness";
const URL: &str = "/static/witness.woff2";

fn font_display() -> FontDisplay {
    FontDisplay::Swap
}

fn faces() -> Vec<FontFace> {
    vec![
        font_face!(font-family: FAMILY; src: local("Witness")),
        font_face!(font-family: FAMILY; src: url(URL); font-display: (font_display())),
    ]
}

pub static WITNESS: Font = font!(FAMILY, faces());
