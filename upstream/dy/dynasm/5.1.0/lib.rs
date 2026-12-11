pub fn bytes(header: [u8; 2], payload: Vec<u8>) -> Vec<u8> {
    let mut writer = dynasmrt::SimpleAssembler::new();
    dynasmrt::dynasm!(writer; .bytes header; .bytes payload);
    writer.finalize()
}

pub fn backwards_bytes(payload: Vec<u8>) -> Vec<u8> {
    let mut writer = dynasmrt::SimpleAssembler::new();
    dynasmrt::dynasm_backwards!(writer; .bytes payload);
    writer.finalize()
}

pub fn aligned(payload: Vec<u8>, alignment: usize) -> Vec<u8> {
    use dynasmrt::DynasmApi;

    let mut writer = dynasmrt::SimpleAssembler::new();
    dynasmrt::dynasm!(writer; .bytes payload);
    dynasmrt::dynasm!(writer; .align alignment, 0);
    writer.finalize()
}
