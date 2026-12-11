use derive_more::Constructor as Make;

#[derive(Make, derive_more::Display, derive_more::Debug)]
#[display("{value}")]
pub struct Packet { value: u16 }

#[derive(derive_more::From)]
pub enum Event { Number(u16), Text(String) }

pub const PACKET: Packet = Packet::new(1);
pub fn conversion() -> Event { 1u16.into() }

#[cfg(test)]
mod tests {
    #[derive(derive_more::Debug, derive_more::Display)]
    struct Wrapper<T>(T);

    #[test]
    fn formatters_accept_a_printable_field() {
        let value = Wrapper(42u32);
        let _ = format!("{value:?} {value}");
    }

    #[cfg(feature = "check-negative")]
    #[test]
    fn formatters_require_the_matching_field_trait() {
        struct Opaque;
        let value = Wrapper(Opaque);
        let _ = format!("{value:?}"); // expected-error E0277
        let _ = format!("{value}"); // expected-error E0277
    }
}

#[cfg(test)]
#[allow(dead_code)]
mod operations;

#[cfg(test)]
mod from_witness;
