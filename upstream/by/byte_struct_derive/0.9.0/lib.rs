#![allow(deprecated)]

use byte_struct::{
    ByteStruct, ByteStructBE, ByteStructLE, ByteStructLen, ByteStructUnspecifiedByteOrder,
};

#[derive(ByteStruct)]
#[byte_struct_le]
pub struct Header {
    pub first: u16,
    #[byte_struct_be]
    pub second: u32,
}

#[derive(ByteStructLE)]
pub struct Little {
    pub size: u16,
}

#[derive(ByteStructBE)]
pub struct Big {
    pub size: u16,
}
