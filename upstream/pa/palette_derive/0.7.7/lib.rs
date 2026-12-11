use core::marker::PhantomData;
use palette::cast::{into_array, ArrayCast};
use palette::convert::FromColorUnclamped;
use palette::white_point::D65;
use palette::{Alpha, WithAlpha, Xyz};

#[derive(ArrayCast)]
#[repr(C, align(4))]
pub struct Channels {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    #[palette(unsafe_zero_sized)]
    pub marker: PhantomData<()>,
}

pub fn channels(value: Channels) -> [f32; 3] {
    into_array(value)
}

#[derive(WithAlpha)]
pub struct Color<T>(pub T);

pub fn external_alpha(value: Color<f32>) -> Alpha<Color<f32>, f32> {
    value.with_alpha(0.5)
}

type Scalar = f32;

#[derive(WithAlpha, FromColorUnclamped)]
#[palette(component = "Scalar", white_point = "D65", skip_derives(Xyz))]
pub struct WithOpacity {
    pub light: Scalar,
    #[palette(alpha)]
    pub opacity: Scalar,
}

impl FromColorUnclamped<Xyz<D65, Scalar>> for WithOpacity {
    fn from_color_unclamped(value: Xyz<D65, Scalar>) -> Self {
        Self {
            light: value.y,
            opacity: 1.0,
        }
    }
}

impl FromColorUnclamped<WithOpacity> for Xyz<D65, Scalar> {
    fn from_color_unclamped(value: WithOpacity) -> Self {
        Self::new(value.light, value.light, value.light)
    }
}

pub fn internal_alpha(value: Alpha<Xyz<D65, Scalar>, Scalar>) -> (WithOpacity, Scalar) {
    WithOpacity::from_color_unclamped(value).split()
}
