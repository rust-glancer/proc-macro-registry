use usbd_hid::descriptor::generator_prelude::*;

#[gen_hid_descriptor(
    (collection = APPLICATION, usage_page = GENERIC_DESKTOP, usage = POINTER) = {
        value = input;
    }
)]
pub struct SensorReport {
    pub value: i16,
}

pub fn descriptor() -> &'static [u8] {
    SensorReport::desc()
}

pub fn report(buffer: &mut [u8]) -> Result<usize, usbd_hid::descriptor::BufferOverflow> {
    SensorReport { value: 2 }.serialize(buffer)
}
