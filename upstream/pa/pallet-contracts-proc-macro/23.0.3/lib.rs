use pallet_contracts_proc_macro::{define_env, WeightDebug};
use sp_weights::Weight;

#[derive(WeightDebug)]
pub struct Cost {
    pub runtime: Weight,
}

pub trait Ext {}
pub struct AllowUnstableInterface;
pub struct AllowDeprecatedInterface;

pub mod wasm {
    pub mod runtime {
        pub struct Runtime<'a, E>(core::marker::PhantomData<&'a E>);
    }

    pub use runtime::Runtime;

    pub trait Environment<T> {
        fn define(
            store: &mut wasmi::Store<T>,
            linker: &mut wasmi::Linker<T>,
            allow_unstable: super::AllowUnstableInterface,
            allow_deprecated: super::AllowDeprecatedInterface,
        ) -> Result<(), wasmi::errors::LinkerError>;
    }
}

#[define_env]
mod api {}
