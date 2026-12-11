#![allow(non_snake_case)]

use rxing_one_d_proc_derive::EANReader;

pub struct DecodeHints;
pub struct RXingResult;
pub struct Exceptions;

pub mod common {
    pub struct BitArray;
}

pub mod oned {
    pub trait OneDReader {
        fn decode_row(
            &mut self,
            row_number: u32,
            row: &crate::common::BitArray,
            hints: &crate::DecodeHints,
        ) -> Result<crate::RXingResult, crate::Exceptions>;
    }
}

#[derive(EANReader)]
pub struct Decoder;

impl Decoder {
    fn find_start_guard_pattern(&self, _row: &common::BitArray) -> Result<[usize; 2], Exceptions> {
        Ok([0, 1])
    }

    fn decodeRowWithGuardRange(
        &mut self,
        _row_number: u32,
        _row: &common::BitArray,
        _bounds: &[usize; 2],
        _hints: &DecodeHints,
    ) -> Result<RXingResult, Exceptions> {
        Ok(RXingResult)
    }
}
