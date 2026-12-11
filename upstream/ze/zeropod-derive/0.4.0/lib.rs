use zeropod::{Layout, ZeroPod};

#[derive(ZeroPod)]
pub struct Header {
    pub count: u32,
    #[borsh(skip)]
    pub cached: bool,
}

pub fn view(bytes: &[u8]) -> Result<&HeaderView, zeropod::Error> {
    Header::view(bytes)
}

pub fn read_count(value: &HeaderView) -> <u32 as ZeroPod>::Ref<'_> {
    value.count()
}

pub fn to_owned(value: &HeaderView) -> Header {
    value.to_owned()
}

pub fn view_size(value: &HeaderView) -> usize {
    value.size()
}

pub fn edit(value: &mut HeaderView) -> zeropod::Edit<'_, Header> {
    value.edit()
}
