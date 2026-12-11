#[repr(C)]
#[derive(dataview::Pod, dataview::Fields)]
pub struct Header {
    pub code: u16,
    length: u16,
}

pub fn framed<T: dataview::Pod>() {}

pub const FIELD: dataview::Field<Header, u16> = Header::code;

pub fn signatures() {
    framed::<Header>();
}
