proc_strarray::str_array!(MARKER, b"hi", 2);
proc_strarray::str_array0!(MARKER_ZERO, "hi");

pub fn markers() -> (
    [u8; proc_strarray::str_len!("hi")],
    [u8; proc_strarray::str_len0!(b"hi")],
) {
    (MARKER, MARKER_ZERO)
}

pub const BORROWED: &[u8; 2] = proc_strarray::str_bytes!("hi");
pub const TERMINATED: &[u8; 3] = proc_strarray::str_bytes0!(b"hi");
pub const REPEATED: &[u8; 8] = proc_strarray::str_repeat_bytes!("é", 4);
pub const EMPTY_TERMINATED: &[u8; 1] = proc_strarray::str_repeat_bytes0!(b"hi", 0);
