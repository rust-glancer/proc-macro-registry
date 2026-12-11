use qmetaobject::{QEnum, QGadget, QString, SimpleListItem};

#[derive(SimpleListItem)]
pub struct Data {
    pub name: QString,
    pub enabled: bool,
}

#[derive(QEnum)]
#[repr(u8)]
pub enum Mode {
    Hidden,
    Visible,
}

#[derive(QGadget)]
pub struct Gadget {
    pub enabled: bool,
}
