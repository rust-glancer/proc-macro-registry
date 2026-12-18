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

#[derive(derive_more::IsVariant, derive_more::Unwrap, derive_more::TryUnwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(owned, ref, ref_mut)]
pub enum Reply<T> {
    NoData,
    NewValue(T),
    OldPair(T, u16),
    #[unwrap(ignore)]
    #[try_unwrap(ignore)]
    Failure {
        code: u32,
    },
}

pub fn variants(mut reply: Reply<u32>) {
    let is_failure = reply.is_failure();
    let _: bool = is_failure;
    let pair = reply.unwrap_old_pair_ref();
    let _: (&u32, &u16) = pair;
    let _: &mut u32 = reply.unwrap_new_value_mut();
    let _: Result<(), derive_more::TryUnwrapError<&Reply<u32>>> = reply.try_unwrap_no_data_ref();
    let value = reply.try_unwrap_new_value_mut();
    let _: Result<&mut u32, derive_more::TryUnwrapError<&mut Reply<u32>>> = value;
    let _: Result<u32, derive_more::TryUnwrapError<Reply<u32>>> = reply.try_unwrap_new_value();
}

#[derive(derive_more::IsVariant, derive_more::TryUnwrap, derive_more::Unwrap)]
pub enum Choice {
    #[is_variant]
    #[try_unwrap]
    Selected(u32),
    Other,
}

pub fn selected(choice: Choice) -> u32 {
    if choice.is_selected() {
        choice.unwrap_selected()
    } else {
        choice.try_unwrap_selected().unwrap_or_default()
    }
}

#[derive(derive_more::AsRef)]
#[as_ref(str, [u8], String)]
pub struct Text(String);

#[derive(derive_more::AsRef, derive_more::AsMut, derive_more::Deref, derive_more::DerefMut)]
pub struct Spanned<T> {
    pub span: Span,
    #[deref(forward)]
    #[deref_mut(forward)]
    #[as_ref(T)]
    #[as_mut(T)]
    node: Box<T>,
}

pub fn explicit_targets(text: Text, mut item: Spanned<u32>) {
    let _: &str = text.as_ref();
    let _: &[u8] = text.as_ref();
    let _: &String = text.as_ref();
    let node = item.as_ref();
    let _: &u32 = node;
    let node_mut = item.as_mut();
    let _: &mut u32 = node_mut;
}

pub struct Span;

impl Span {
    pub fn start(&self) -> usize {
        0
    }
}

pub fn fill(word: &mut Spanned<String>) {
    word.push_str("done");
}
