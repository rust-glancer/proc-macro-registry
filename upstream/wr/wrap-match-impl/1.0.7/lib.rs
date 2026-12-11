#[wrap_match::wrap_match]
pub fn read(value: u16) -> Result<u16, std::io::Error> {
    Ok(value)
}

#[wrap_match::wrap_match(disregard_result = true)]
pub async fn visit(value: u16) -> Result<u16, std::io::Error> {
    Ok(value)
}

pub async fn check() -> (u16, ()) {
    (read(5).unwrap(), visit(6).await)
}
