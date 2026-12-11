cfg_tt::cfg_tt! {
    #[cfg(target_pointer_width = "64")] {
        pub struct Address(pub u64);

        pub fn address() -> Address {
            Address(0)
        }
    }
    #[cfg(windows)] { pub struct Window; }
    #[cfg(not(windows))] { pub struct Terminal; }
}

#[cfg(target_pointer_width = "64")]
pub fn width() -> u64 {
    address().0
}

#[cfg(windows)]
pub const PLATFORM: Window = Window;

#[cfg(not(windows))]
pub const PLATFORM: Terminal = Terminal;
