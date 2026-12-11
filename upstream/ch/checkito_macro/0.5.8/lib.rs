pub fn regex() -> impl checkito::Generate<Item = String> {
    checkito::regex!("[a-z]{2}", 4)
}

pub fn fixed() -> impl checkito::Generate<Item = bool> {
    checkito::constant!(true)
}

#[checkito::check(_)]
fn any_char(character: char) {
    assert!(character.len_utf8() <= 4);
}
