pub fn styled(label: &str) {
    let _ = biome_console::markup!(<Emphasis>{label}</Emphasis>);
}

pub fn linked(path: &str) {
    let _ = biome_console::markup!(<Hyperlink href={path}>"open"</Hyperlink>);
}
