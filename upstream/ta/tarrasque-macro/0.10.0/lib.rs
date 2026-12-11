use tarrasque::{extract, Endianness, ExtractResult, Span, Stream};

extract! {
    pub struct Point[4](endianness: Endianness) {
        pub x: u16 = [endianness],
        pub y: u16 = [endianness],
    }
}

pub fn point<'a>(stream: &mut Stream<'a>, endianness: Endianness) -> ExtractResult<'a, Point> {
    let _span = Point::SPAN;
    stream.extract(endianness)
}
