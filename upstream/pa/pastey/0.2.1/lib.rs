use pastey::paste;

paste! {
    #[inline]
    pub fn [<get_ value>](value: u32) -> u32 {
        value
    }
}

paste! {
    pub const [<DMA _UART _RX _ID>]: u32 = 42;
}

paste! {
    #[derive(Clone)]
    pub struct [<Row Data>] {
        pub count: u32,
    }
}

pub fn read() -> u32 {
    paste! { [<get_ value>](7) }
}

paste! {
    impl RowData {
        pub fn [<get_ count>](&self) -> u32 {
            self.count
        }
    }
}

pastey::paste! {
    pub const [<CHANNEL_ 2>]: u8 = 2;
}

pub fn literal_piece() -> u8 {
    CHANNEL_2
}

pub trait Codec {
    fn read_u32(bytes: &[u8]) -> u32;
}

pub unsafe trait Read<'a, C> {
    type Value;
    fn read(bytes: &'a [u8]) -> Self::Value;
}

paste! {
    unsafe impl<'a, C: Codec> Read<'a, C> for u32 {
        type Value = u32;
        fn read(bytes: &'a [u8]) -> Self::Value {
            C::[<read_ u32>](bytes)
        }
    }
}

pub fn decode<C: Codec>(bytes: &[u8]) -> u32 {
    <u32 as Read<'_, C>>::read(bytes)
}

pub trait Source {
    fn get_tag(&mut self) -> u32;
}

paste! {
    pub fn [<read_ tag>]<R: Source>(reader: &mut R) -> u32 {
        reader.[<get_ tag>]()
    }
}

paste! {
    static [<BASE_ 16>]: u32 = 16;

    #[inline]
    pub fn [<parse_ 16>]<'i>(text: &'i str) -> &'i str {
        text
    }
}

paste! {
    pub async fn [<check_ count>](n: u32) -> u32 { n }
}

pub fn parse(value: &str) -> (&str, u32) {
    (parse_16(value), BASE_16)
}

#[macro_export]
macro_rules! count_default {
    () => {
        12
    };
}

#[macro_export]
macro_rules! make_reader {
    ($field:ident($suffix:ident, $value:expr)) => {
        pastey::paste! {
            pub fn [<$field $suffix>]() -> u32 { $value }
        }
    };
}

macro_rules! readers {
    ($field:ident) => {
        pastey::paste! {
            $crate::make_reader!($field([<_with_ default>], $crate::[<$field _default>]!()));
            $crate::make_reader!($field(_direct, 3));
        }
    };
}

readers!(count);

pub fn read_counts() -> (u32, u32) {
    (count_with_default(), count_direct())
}

macro_rules! factory {
    ($ty:ident, $name:ident, $new:path) => {
        paste! {
            #[doc = concat!("Create a default ", stringify!($ty))]
            pub fn $name() -> $ty { $new() }
        }
    };
}

paste! {
    #[doc = "Start a fresh count with an offset."]
    pub fn start_count(offset: u32) -> u32 {
        initial_count() + offset
    }
    factory!(u32, initial_count, u32::default);
}

paste! {
    #[doc = "Read the default count."]
    pub fn default_count() -> u32 { [<initial_ count>]() }
}

pub fn generated_counts() -> (u32, u32, u32) {
    (initial_count(), start_count(1), default_count())
}

macro_rules! accessors {
    ($read:ident, { $write:ident }) => {
        pub fn $read() -> u32 { 1 }
        pub fn $write(_: u32) {}
    };
    ($read:ident, $other:tt) => {
        pub fn $read() -> bool { false }
    };
}

paste! {
    accessors!([<get_ count>], { [<set_ count>] });
}

pub fn copy_count() {
    set_count(get_count());
}

paste! {
    pub const fn [<cold_ DecodeError:snake _ InvalidValue:snake>]<T>(byte: u8) -> Result<T, u8> {
        Err(byte)
    }
}

pub fn invalid_value() -> Result<u32, u8> {
    cold_decode_error_invalid_value(5)
}
