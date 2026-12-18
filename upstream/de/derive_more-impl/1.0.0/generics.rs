#[derive(derive_more::AsRef, derive_more::AsMut)]
#[as_ref(forward)]
#[as_mut(forward)]
struct Buffer<'a, T: 'a = u8, const N: usize = 4>(&'a mut [T; N])
where
    T: Copy;

#[derive(derive_more::AsRef, derive_more::AsMut)]
struct Selection<T> {
    #[as_ref]
    #[as_mut]
    value: T,
    tag: u8,
}

#[derive(derive_more::AsMut)]
struct ForwardField<T>(#[as_mut(forward)] Vec<T>, u8);

#[derive(derive_more::Into)]
struct WithMarker<T>(u32, #[into(skip)] std::marker::PhantomData<T>);

#[derive(derive_more::From)]
#[from(forward)]
struct Batch<T: Clone>(Vec<T>)
where
    T: Send;

#[derive(derive_more::Into)]
struct Unpack<T>(Vec<T>);

#[derive(derive_more::From, derive_more::TryInto)]
enum Event<T> {
    #[from(forward)]
    Items(Vec<T>),
}

fn conversions(mut buffer: Buffer<'_>, mut selection: Selection<u32>) {
    let _: &[u8] = buffer.as_ref();
    let _: &mut [u8] = buffer.as_mut();
    let _: &u32 = selection.as_ref();
    let _: &mut u32 = selection.as_mut();
    let mut field = ForwardField(vec![1u8], 0);
    let _: &mut [u8] = field.as_mut();
    let _: u32 = WithMarker::<Opaque>(1, std::marker::PhantomData).into();
    let batch = Batch::<u32>::from([1, 2]);
    let _: Vec<u32> = Unpack(batch.0).into();
    let event = Event::<u32>::from([3, 4]);
    let _: Result<Vec<u32>, derive_more::TryIntoError<Event<u32>>> = event.try_into();
}

#[derive(
    derive_more::Add,
    derive_more::AddAssign,
    derive_more::Sub,
    derive_more::SubAssign,
    derive_more::BitAnd,
    derive_more::BitAndAssign,
    derive_more::BitOr,
    derive_more::BitOrAssign,
    derive_more::BitXor,
    derive_more::BitXorAssign,
    derive_more::Neg,
    derive_more::Not,
    derive_more::Sum,
    derive_more::Mul,
    derive_more::Product,
    derive_more::Binary,
    derive_more::Octal,
    derive_more::LowerHex,
    derive_more::UpperHex,
    derive_more::LowerExp,
    derive_more::UpperExp,
    derive_more::Pointer,
)]
#[mul(forward)]
struct Number<T>(T);

#[derive(
    derive_more::MulAssign,
    derive_more::Div,
    derive_more::DivAssign,
    derive_more::Rem,
    derive_more::RemAssign,
    derive_more::Shl,
    derive_more::ShlAssign,
    derive_more::Shr,
    derive_more::ShrAssign,
)]
struct Scalar<T>(T);

#[derive(derive_more::Add, derive_more::PartialEq, derive_more::Eq, derive_more::Debug)]
struct Tagged<T, Tag> {
    value: T,
    #[add(skip)]
    #[eq(skip)]
    #[debug(skip)]
    tag: Tag,
}

#[derive(derive_more::Display)]
#[display(bound(T: std::fmt::Debug))]
#[display("{_0:?}")]
struct AsDebug<T>(T);

#[derive(derive_more::Add)]
enum Choice<T> {
    One(T),
    Two(T),
}

#[derive(derive_more::Debug, derive_more::Display, derive_more::Error)]
#[display("operation failed")]
struct Failure<E> {
    source: Option<E>,
}

#[derive(derive_more::Debug, derive_more::Display, derive_more::Error)]
struct Cause<E>(pub E);

struct Opaque;

fn operations(mut scalar: Scalar<u32>) {
    let _: Number<i32> = [Number(1), Number(2)].into_iter().sum();
    let _: Number<i32> = [Number(1), Number(2)].into_iter().product();
    let _: Number<i32> = -Number(1) + !Number(2);
    let _: Result<Choice<u32>, _> = Choice::One(2u32) + Choice::One(1);
    scalar *= 2u32;
    let _: Scalar<u32> = scalar >> 1u8;
    let n = Number(42u32);
    let _ = format!("{n:b} {n:o} {n:x} {n:X} {n:e} {n:E}");
    let _ = format!("{:p}", Number(&42));
    let make = || Tagged {
        value: 1u32,
        tag: Opaque,
    };
    let pair = make() + make();
    fn require_eq<T: Eq>(_: &T) {}
    require_eq(&pair);
    let _ = format!("{pair:?} {}", AsDebug(42));
    let failure = Failure::<std::io::Error> { source: None };
    let _ = std::error::Error::source(&failure);
    let _ = std::error::Error::source(&Cause(failure));
}

#[cfg(feature = "check-negative")]
fn missing_bounds(value: crate::Score<Opaque>, rows: crate::Rows<u32>, item: crate::Wrapper<u32>) {
    let _ = value + crate::Score(Opaque); // expected-error E0369
    let _ = rows["index"]; // expected-error E0277
    let _: &str = item.as_ref(); // expected-error E0308
}

// Keep each expected error on the line rustc points to, including the enum names.
#[cfg(feature = "check-negative")]
#[rustfmt::skip]
mod rejected {
    #[derive(derive_more::Into)]
    struct Unpack<T>(T); // expected-error E0210

    #[derive(derive_more::TryInto)]
    enum Event<T> { // expected-error E0210
        Item(T),
    }

    #[derive(derive_more::From)] // expected-error E0119
    #[from(forward)]
    struct Forward<T>(T);

    #[derive(derive_more::TryFrom)]
    #[try_from(repr)]
    #[repr(u8)]
    enum Code< // expected-error E0107
        const N: usize, // expected-error E0109
    > {
        First,
    }
}
