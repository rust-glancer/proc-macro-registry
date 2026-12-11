use mli_contract_macros::{ConfigAxes, ParamScalar, Slots};

pub mod engine {
    pub mod indicator_id {
        pub type IndicatorId = u8;
    }
}

pub mod contract {
    use crate::engine::indicator_id::IndicatorId;
    use core::hash::Hasher;

    pub trait ParamScalar {
        fn scalar_hash<H: Hasher>(&self, state: &mut H);
    }

    pub struct Slot(pub &'static [IndicatorId]);

    impl Slot {
        pub const fn new(values: &'static [IndicatorId]) -> Self {
            Self(values)
        }
    }

    pub trait SlotField {
        const CANDIDATES: &'static [IndicatorId];
        fn member_id(&self) -> IndicatorId;
    }

    #[derive(Clone, Hash)]
    pub enum Param<T> {
        Solo(T),
    }

    impl Param<usize> {
        pub fn range(lo: usize, _: usize, _: usize) -> Self {
            Self::Solo(lo)
        }
        pub fn cardinality(&self) -> u128 {
            1
        }
        pub fn value_at(&self, _: usize) -> usize {
            self.resolved()
        }
        pub fn resolved(&self) -> usize {
            let Self::Solo(value) = self;
            *value
        }
    }

    pub trait Config {
        fn defaults() -> Self;
    }

    pub struct CubeIter<F>(u128, F);

    impl<F> CubeIter<F> {
        pub fn new(total: u128, decode: F) -> Self {
            Self(total, decode)
        }
    }

    impl<F, T> Iterator for CubeIter<F>
    where
        F: FnMut(u128) -> T,
    {
        type Item = T;
        fn next(&mut self) -> Option<T> {
            if self.0 == 0 {
                return None;
            }
            self.0 -= 1;
            Some((self.1)(self.0))
        }
    }
}

use contract::{Config, Param, SlotField};

#[derive(Hash, ParamScalar)]
pub enum Choice {
    One,
}

pub struct Input(u8);

impl SlotField for Input {
    const CANDIDATES: &'static [u8] = &[1];
    fn member_id(&self) -> u8 {
        self.0
    }
}

#[derive(Slots)]
pub struct Mix {
    #[slot]
    input: Input,
}

#[derive(ConfigAxes)]
pub struct Sweep {
    period: Param<usize>,
}

impl Config for Sweep {
    fn defaults() -> Self {
        Self {
            period: Param::Solo(2),
        }
    }
}
