use colorthis::{rgb, rgba, rgbaf, rgbf};

pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

fn rgb_array(r: u8, g: u8, b: u8) -> [u8; 3] {
    [r, g, b]
}

fn rgba_array(r: u8, g: u8, b: u8, a: u8) -> [u8; 4] {
    [r, g, b, a]
}

fn float_array(r: f32, g: f32, b: f32, a: f32) -> [f32; 4] {
    [r, g, b, a]
}

pub fn samples(byte: u8, normalized: f32) -> ([u8; 3], [u8; 4], Color, [f32; 4]) {
    (
        rgb!(rgb_array, (byte, byte, 0, 255)),
        rgba!(rgba_array, (byte, byte, 0)),
        rgbf!(Color, (normalized, 0.0, 1.0) => { red, green, blue }),
        rgbaf!(float_array, (normalized, 0.0, 1.0)),
    )
}
