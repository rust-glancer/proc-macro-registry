use stylo_derive::{
    Animate, ComputeSquaredDistance, Parse, SpecifiedValueInfo, ToAnimatedValue, ToAnimatedZero,
    ToComputedValue, ToCss, ToResolvedValue, ToTyped,
};

pub mod values {
    pub mod animated {
        pub struct Procedure;
        pub struct Context;
        pub trait Animate: Sized {
            fn animate(&self, other: &Self, procedure: Procedure) -> Result<Self, ()>;
        }
        pub trait ToAnimatedZero: Sized {
            fn to_animated_zero(&self) -> Result<Self, ()>;
        }
        pub trait ToAnimatedValue {
            type AnimatedValue;
            fn from_animated_value(from: Self::AnimatedValue) -> Self;
            fn to_animated_value(self, context: &Context) -> Self::AnimatedValue;
        }
    }
    pub mod distance {
        pub struct SquaredDistance;
        impl SquaredDistance {
            pub fn from_sqrt(_: f64) -> Self {
                Self
            }
        }
        pub trait ComputeSquaredDistance {
            fn compute_squared_distance(&self, other: &Self) -> Result<SquaredDistance, ()>;
        }
    }
    pub mod computed {
        pub struct Context;
        pub trait ToComputedValue {
            type ComputedValue;
            fn from_computed_value(from: &Self::ComputedValue) -> Self;
            fn to_computed_value(&self, context: &Context) -> Self::ComputedValue;
        }
    }
    pub mod resolved {
        pub struct Context;
        pub trait ToResolvedValue {
            type ResolvedValue;
            fn from_resolved_value(from: Self::ResolvedValue) -> Self;
            fn to_resolved_value(self, context: &Context) -> Self::ResolvedValue;
        }
    }
}

pub mod parser {
    pub struct ParserContext;
    pub trait Parse: Sized {
        fn parse(
            context: &ParserContext,
            input: &mut cssparser::Parser,
        ) -> Result<Self, style_traits::ParseError>;
    }
}

pub mod typed_om {
    pub struct KeywordValue(pub style_traits::CssString);
    pub enum TypedValue {
        Keyword(KeywordValue),
    }
    pub trait ToTyped {
        fn to_typed(&self, dest: &mut thin_vec::ThinVec<TypedValue>) -> Result<(), ()>;
    }
}

#[derive(
    Clone,
    Animate,
    ComputeSquaredDistance,
    ToAnimatedZero,
    ToAnimatedValue,
    ToComputedValue,
    ToResolvedValue,
)]
pub struct Sample;

#[derive(ToCss, Parse, SpecifiedValueInfo, ToTyped)]
#[css(derive_debug)]
#[value_info(ty = "COLOR")]
pub enum Keyword {
    Auto,
    None,
}
