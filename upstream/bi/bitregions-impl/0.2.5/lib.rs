bitregions::bitregions! {
    pub Flags u16 {
        READY: 0b0001,
        STATE: 0b0110 | 0..=3,
    }
    pub fn clear(&mut self) {
        *self = Self::new(0u16);
    }
}

pub fn flags() -> Flags {
    Flags::new(Flags::READY)
}
