use derive_more::Constructor as Make;

#[derive(Make, derive_more::Display, derive_more::Debug)]
#[display("{value}")]
pub struct Packet {
    value: u16,
}

#[derive(derive_more::From)]
pub enum Event {
    Number(u16),
    Text(String),
}

pub const PACKET: Packet = Packet::new(1);
pub fn conversion() -> Event {
    1u16.into()
}

#[derive(derive_more::AsRef, derive_more::AsMut)]
pub struct Wrapper<T: Clone = u32>(T)
where
    T: Send;

#[derive(derive_more::Index, derive_more::IndexMut, derive_more::IntoIterator)]
#[into_iterator(owned, ref, ref_mut)]
pub struct Rows<T: Clone = u32>(Vec<T>)
where
    T: Send;

#[derive(derive_more::Add, derive_more::Mul)]
pub struct Score<T>(T);

pub fn use_generics(mut item: Wrapper<u32>, mut rows: Rows<u32>, score: Score<u32>) {
    use std::ops::{Add, Index, IndexMut, Mul};

    let projected = item.as_ref();
    let _: &u32 = projected;
    let mutable = item.as_mut();
    let _: &mut u32 = mutable;

    let indexed = rows.index(0usize);
    let _: &u32 = indexed;
    let assigned = rows.index_mut(0usize);
    let _: &mut u32 = assigned;

    let shared = (&rows).into_iter();
    let _: std::slice::Iter<'_, u32> = shared;
    let borrowed = (&mut rows).into_iter();
    let _: std::slice::IterMut<'_, u32> = borrowed;
    let _: std::vec::IntoIter<u32> = rows.into_iter();

    let added = score.add(Score(2));
    let scaled = added.mul(3u32);
    let _: Score<u32> = scaled;
}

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

#[cfg(test)]
#[allow(dead_code)]
mod generics;
