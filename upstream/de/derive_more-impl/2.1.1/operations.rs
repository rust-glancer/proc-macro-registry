use derive_more::{Deref, DerefMut, IntoIterator};
use std::{num::ParseIntError, ops::Deref as _};

#[derive(
    derive_more::Add,
    derive_more::Sub,
    derive_more::BitAnd,
    derive_more::BitOr,
    derive_more::BitXor,
    derive_more::AddAssign,
    derive_more::SubAssign,
    derive_more::BitAndAssign,
    derive_more::BitOrAssign,
    derive_more::BitXorAssign,
    derive_more::Neg,
    derive_more::Not,
    derive_more::Sum,
    derive_more::Binary,
    derive_more::Octal,
    derive_more::LowerHex,
    derive_more::UpperHex,
)]
struct Number(i32);

#[derive(
    derive_more::Mul,
    derive_more::Div,
    derive_more::Rem,
    derive_more::Shl,
    derive_more::Shr,
    derive_more::MulAssign,
    derive_more::DivAssign,
    derive_more::RemAssign,
    derive_more::ShlAssign,
    derive_more::ShrAssign,
)]
struct Scalar(i32);

#[derive(derive_more::Mul, derive_more::Product)]
#[mul(forward)]
struct Product(i32);

#[derive(derive_more::Add)]
enum Addable {
    One(i32),
    Two(i32),
}

#[derive(derive_more::LowerExp, derive_more::UpperExp)]
struct Exponent(f64);

#[derive(derive_more::Pointer)]
struct Pointer(*const u8);

fn operations(mut value: Number, mut scalar: Scalar, product: Product) {
    let _: Number = Number(1) + Number(2);
    let _: Result<Addable, derive_more::BinaryError> = Addable::One(1) + Addable::Two(2);
    let _: Number = Number(1) - Number(2);
    let _: Number = Number(1) & Number(2);
    let _: Number = Number(1) | Number(2);
    let _: Number = Number(1) ^ Number(2);
    let _: Number = -Number(1);
    let _: Number = !Number(1);
    value += Number(1);
    value -= Number(1);
    value &= Number(1);
    value |= Number(1);
    value ^= Number(1);

    let _: String = format!("{value:b} {value:o} {value:x} {value:X}");
    let _: Number = [value, Number(1)].into_iter().sum();
    let _: Product = [product, Product(1)].into_iter().product();

    let _: Scalar = Scalar(1) * 3;
    let _: Scalar = Scalar(1) / 3;
    let _: Scalar = Scalar(1) % 3;
    let _: Scalar = Scalar(1) << 3;
    let _: Scalar = Scalar(1) >> 3;
    scalar *= 3;
    scalar /= 3;
    scalar %= 3;
    scalar <<= 3;
    scalar >>= 3;

    let val = Exponent(3.0);
    let ptr = Pointer(std::ptr::null());
    let _: String = format!("{val:e} {val:E} {ptr:p}");
}

#[derive(Deref, DerefMut)]
struct Selected<T> {
    #[deref]
    #[deref_mut]
    value: T,
    tag: bool,
}

#[derive(Deref)]
#[deref(forward)]
struct Forwarded(Vec<u8>);

#[derive(derive_more::Index, derive_more::IndexMut)]
struct Indexable(
    #[index(ignore)]
    #[index_mut(ignore)]
    u8,
    Vec<u32>,
);

#[derive(IntoIterator)]
struct Bytes<const N: usize>([u8; N]);

#[derive(IntoIterator)]
#[into_iterator(ref, ref_mut)]
struct Shared(Vec<u8>);

#[derive(derive_more::AsRef, derive_more::AsMut)]
struct Projected(
    #[as_ref(skip)]
    #[as_mut(skip)]
    String,
    u8,
);

#[derive(derive_more::AsRef)]
#[as_ref(forward)]
struct ForwardRef(String);

#[derive(derive_more::Into)]
struct Converted(u16, #[into(skip)] String, bool);

#[derive(derive_more::FromStr)]
struct Parsed<T>(T);

#[derive(derive_more::FromStr)]
enum Mode {
    Enabled,
    Disabled,
}

struct ConversionError;

fn convert_error(_: ParseIntError) -> ConversionError {
    ConversionError
}

#[derive(derive_more::FromStr)]
#[from_str(error(ConversionError, convert_error))]
struct CustomError(u16);

#[derive(derive_more::TryFrom)]
#[try_from(repr)]
#[repr(u16)]
enum Code {
    First,
}

#[derive(derive_more::TryInto)]
enum Payload {
    Data(u16, bool),
}

#[derive(derive_more::PartialEq, derive_more::Eq)]
struct Comparable(u8, #[partial_eq(skip)] Opaque);

struct Opaque;

#[derive(Debug, derive_more::Display, derive_more::Error)]
#[display("wraps a source error")]
struct ErrorWithCause {
    #[error(source)]
    cause: std::io::Error,
}

fn conversions(
    mut selected: Selected<u8>,
    forwarded: Forwarded,
    mut index: Indexable,
    mut shared: Shared,
    mut projected: Projected,
    error: &ErrorWithCause,
) {
    *selected = 7;
    let _: &u8 = selected.deref();
    let _: &[u8] = forwarded.deref();
    index[0usize] = 4;
    let _: u32 = index[0usize];
    let _: u8 = Bytes([3]).into_iter().next().unwrap();
    let _: &u8 = (&shared).into_iter().next().unwrap();
    let _: &mut u8 = (&mut shared).into_iter().next().unwrap();
    let _: &u8 = projected.as_ref();
    let _: &mut u8 = projected.as_mut();
    let _: &str = ForwardRef(String::new()).as_ref();
    let _: (u16, bool) = Converted(1, String::new(), true).into();
    let _: Result<Parsed<u16>, ParseIntError> = "3".parse();
    let _: Result<Mode, derive_more::FromStrError> = "enabled".parse();
    let _: Result<CustomError, ConversionError> = "3".parse();
    let _: Result<Code, derive_more::TryFromReprError<u16>> = Code::try_from(1);
    let _: Result<(u16, bool), derive_more::TryIntoError<Payload>> =
        Payload::Data(1, true).try_into();
    let _: bool = Comparable(1, Opaque) == Comparable(1, Opaque);
    let _: Option<&dyn std::error::Error> = std::error::Error::source(error);
}
