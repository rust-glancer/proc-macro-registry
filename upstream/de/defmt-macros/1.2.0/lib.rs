use defmt::info as report;

pub fn logs(code: u8) {
    let (): () = defmt::trace!("code = {=u8}", code);
    let (): () = defmt::debug!("code = {=u8}", code);
    let (): () = report!("code = {=u8}", code);
    let (): () = defmt::warn!("code = {=u8}", code);
    let (): () = defmt::error!("code = {=u8}", code);
    let (): () = defmt::println!("code = {=u8}", code);
}

pub fn checks(actual: u8, wanted: u8, id: u8) {
    defmt::assert!(actual > 0, "request {}", id);
    defmt::assert_eq!(actual, wanted, "request {}", id);
    defmt::assert_ne!(actual, wanted, "request {}", id);
    defmt::debug_assert!(actual > 0, "request {}", id);
    defmt::debug_assert_eq!(actual, wanted, "request {}", id);
    defmt::debug_assert_ne!(actual, wanted, "request {}", id);
}

pub fn values(value: Option<u8>) -> (u8, bool) {
    let number: u8 = defmt::unwrap!(value, "value missing");
    defmt::dbg!(number, true)
}

pub fn format_value(formatter: defmt::Formatter<'_>, code: u8) {
    defmt::write!(formatter, "code = {=u8}", code)
}

pub fn diverge(code: u8, action: u8) -> ! {
    match action {
        0 => defmt::panic!("failure: {}", code),
        1 => defmt::todo!("failure: {}", code),
        _ => defmt::unreachable!("failure: {}", code),
    }
}

#[defmt::global_logger]
struct Logger;

unsafe impl defmt::Logger for Logger {
    fn acquire() {}
    unsafe fn flush() {}
    unsafe fn release() {}
    unsafe fn write(_: &[u8]) {}
}

#[defmt::panic_handler]
fn on_panic() -> ! {
    loop {}
}

defmt::timestamp!("{=u32}", read_ticks());

fn read_ticks() -> u32 {
    0
}

use defmt as logs;

#[derive(defmt::Format)]
pub struct Frame {
    pub count: u8,
    #[defmt(Debug2Format)]
    pub info: &'static str,
}

#[derive(defmt::Format)]
#[defmt(crate = crate::logs, transparent, bound(T: crate::logs::Format + Clone))]
pub struct Wrapped<T>(pub T)
where
    T: Clone;

defmt::bitflags! {
    pub struct Flags: u8 {
        const READY = 1;
    }
}

pub fn status() -> defmt::Str {
    let _: Flags = Flags::READY;
    defmt::intern!("request")
}

#[derive(defmt::Format)]
#[defmt(crate = crate::logs, transparent)]
pub struct DisplayName<T>(pub T)
where
    T: Clone;

fn check_generic_format<T: Clone + defmt::Format>(value: &DisplayName<T>) {
    defmt::debug!("{=?}", value);
}
