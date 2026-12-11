use mutview::MutView;

pub struct Header<'a>(pub &'a mut [u8]);

impl<'a> Header<'a> {
    pub fn mut_view(buf: &'a mut [u8]) -> (Self, &'a mut [u8]) {
        let (head, tail) = buf.split_at_mut(1);
        (Self(head), tail)
    }
}

#[derive(MutView)]
pub struct Packet<'a> {
    pub header: Header<'a>,
    pub optional: Option<u16>,
}
