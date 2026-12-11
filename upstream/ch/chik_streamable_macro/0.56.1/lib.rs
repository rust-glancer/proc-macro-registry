use chik_streamable_macro::{Streamable, streamable};

#[streamable]
pub struct Header {
    id: u32,
    flag: bool,
}

#[streamable(no_streamable)]
pub struct Marker {}

#[derive(Streamable)]
pub struct Count(u8);

pub fn encoded() -> chik_traits::chik_error::Result<Vec<u8>> {
    use chik_traits::Streamable;
    let mut out = Vec::new();
    Header::new(1, true).stream(&mut out)?;
    Count(7).stream(&mut out)?;
    Ok(out)
}
