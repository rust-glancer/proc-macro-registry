use mlx_internal_macros::{generate_builder, Buildable, Builder};

pub mod builder {
    pub trait Buildable: Sized {
        type Builder: Builder<Self>;
    }

    pub trait Builder<T: Buildable> {
        type Error: std::error::Error;
        fn build(self) -> Result<T, Self::Error>;
    }
}

#[derive(Buildable)]
#[buildable(root = crate)]
pub struct Linear {
    pub input_dims: i32,
    pub bias: bool,
}

#[derive(Builder)]
#[builder(root = crate)]
pub struct LinearBuilder {
    pub input_dims: i32,
    #[builder(optional, default = DEFAULT_BIAS)]
    pub bias: bool,
}

const DEFAULT_BIAS: bool = true;

generate_builder! {
    /// Activation with a configurable axis.
    #[derive(Debug, Clone, Buildable)]
    #[buildable(root = crate)]
    #[builder(root = crate)]
    pub struct Glu {
        #[builder(optional, default = DEFAULT_AXIS)]
        pub axis: i32,
    }
}

const DEFAULT_AXIS: i32 = -1;

pub fn activation_builder() -> GluBuilder {
    GluBuilder::new().axis(2)
}
