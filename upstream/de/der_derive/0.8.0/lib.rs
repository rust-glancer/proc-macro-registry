use der::{
    BitString as Bits, Choice as Alternative, DecodeValue as ReadValue, EncodeValue as WriteValue,
    Enumerated as Enumerate, Sequence as Record, ValueOrd as Order,
};

type WireError = der::Error;

#[derive(Record, Order)]
#[asn1(error = WireError)]
pub struct Packet {
    pub code: u8,
    #[asn1(default = "initial")]
    pub ready: bool,
}

fn initial() -> bool {
    false
}

#[derive(ReadValue, WriteValue)]
pub struct Payload {
    pub code: u8,
}

#[derive(Alternative)]
pub enum Kind {
    Number(u8),
    Flag(bool),
}

#[derive(Clone, Copy, Enumerate)]
#[repr(u16)]
#[asn1(type = "INTEGER")]
pub enum Code {
    Ready = 1,
    Busy = 2,
}

#[derive(Bits)]
pub struct Flags {
    pub on: bool,
    #[asn1(optional = "true")]
    pub extra: bool,
}

#[derive(Record)]
pub struct Borrowed<'a, T>
where
    T: der::Decode<'a, Error = der::Error> + der::Encode,
{
    pub name: der::asn1::Ia5StringRef<'a>,
    pub value: T,
}

fn borrowed_sequence<'a, T>()
where
    T: der::Decode<'a, Error = der::Error> + der::Encode,
    Borrowed<'a, T>: der::Sequence<'a>,
{
}

const _: fn() = borrowed_sequence::<u8>;

#[test]
fn callers_can_use_generated_der_traits() {
    fn value_traits<T: der::EncodeValue + for<'a> der::DecodeValue<'a, Error = der::Error>>() {}
    fn needs_sequence<T: for<'a> der::Sequence<'a>>() {}
    fn needs_order<T: der::ValueOrd>() {}
    fn needs_choice<T: for<'a> der::Choice<'a>>() {}

    value_traits::<Packet>();
    value_traits::<Payload>();
    value_traits::<Code>();
    value_traits::<Flags>();
    needs_sequence::<Packet>();
    needs_order::<Packet>();
    needs_choice::<Kind>();
    let _: Result<Code, der::Error> = Code::try_from(2u16);
    assert_eq!(<Code as der::FixedTag>::TAG, der::Tag::Integer);
}
