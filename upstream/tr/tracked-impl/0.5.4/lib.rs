fn read_port() -> Option<u16> {
    Some(8080)
}

#[tracked::tracked]
pub fn port() -> Result<u16, tracked::StringError> {
    Ok(read_port()?)
}
