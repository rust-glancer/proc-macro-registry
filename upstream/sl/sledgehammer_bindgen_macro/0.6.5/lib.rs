use sledgehammer_bindgen_macro::bindgen;

#[bindgen]
mod commands {
    struct Buffer;

    fn draw(x: u16, y: u16) {
        "draw($x$, $y$)"
    }

    fn tag(text: &str) {
        "tag($text$)"
    }
}

pub fn witness() -> Vec<u8> {
    let mut buffer = Buffer::default();
    buffer.draw(12, 20);
    buffer.tag("visible");
    buffer.export_memory().collect()
}
