use amap::{amap, amap_d};

pub fn optional() -> [Option<String>; 4] {
    amap! { 1 => String::from("filled") }
}

pub fn explicit_default() -> [u32; 6] {
    amap! { 3 => 7, _ => 0 }
}

pub fn defaulted() -> [u32; 4] {
    amap_d! { 1 => 5 }
}
