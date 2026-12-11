use packed_struct::prelude::{
    PackedStruct, PrimitiveEnum, PrimitiveEnum_i16, PrimitiveEnum_i32, PrimitiveEnum_i64,
    PrimitiveEnum_i8, PrimitiveEnum_u16, PrimitiveEnum_u32, PrimitiveEnum_u64, PrimitiveEnum_u8,
};

#[derive(PackedStruct)]
#[packed_struct(size_bytes = "2", bit_numbering = "lsb0", byte_order = "lsb")]
pub struct Record {
    #[packed_field(bits = "15:0")]
    value: u16,
}

#[derive(PackedStruct)]
pub struct Measurements {
    count: u8,
    temperature: i8,
}

#[derive(Clone, Copy, PrimitiveEnum)]
pub enum Inferred {
    Start = 2,
    Stop,
}

macro_rules! primitive {
    ($name:ident, $derive:ident, $storage:ty) => {
        #[derive(Clone, Copy, $derive)]
        pub enum $name {
            Start = 2,
            Stop,
        }

        const _: fn(&$name) -> $storage = <$name as PrimitiveEnum>::to_primitive;
    };
}

primitive!(Unsigned8, PrimitiveEnum_u8, u8);
primitive!(Unsigned16, PrimitiveEnum_u16, u16);
primitive!(Unsigned32, PrimitiveEnum_u32, u32);
primitive!(Unsigned64, PrimitiveEnum_u64, u64);
primitive!(Signed8, PrimitiveEnum_i8, i8);
primitive!(Signed16, PrimitiveEnum_i16, i16);
primitive!(Signed32, PrimitiveEnum_i32, i32);
primitive!(Signed64, PrimitiveEnum_i64, i64);

pub fn signatures(
    record: &Record,
    measurements: &Measurements,
) -> packed_struct::PackingResult<[[u8; 2]; 2]> {
    let _: u8 = Inferred::Start.to_primitive();
    Ok([record.pack()?, measurements.pack()?])
}
