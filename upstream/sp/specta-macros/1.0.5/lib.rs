#![allow(dead_code)]

extern crate self as rspc;

pub mod internal {
    pub use specta;
}

#[derive(specta::Type)]
struct Response<T>
where
    T: Clone,
{
    data: T,
    #[specta(type = String)]
    key: u32,
}

#[derive(specta::RSPCType)]
enum State {
    Working,
    Done,
}

#[derive(specta::DataTypeFrom)]
struct Fields {
    label: specta::DataType,
    #[specta(skip)]
    hidden: core::marker::PhantomPinned,
}

#[derive(specta::DataTypeFrom)]
struct Pair(specta::DataType, specta::DataType);

#[specta::specta]
/// Documented command.
fn compare(left: String, right: String) -> bool {
    left == right
}

fn check() -> Result<(), specta::ExportError> {
    let _: Vec<specta::GenericType> = <Response<String> as specta::Type>::definition_generics();
    let mut type_map = specta::TypeDefs::default();
    let _: specta::NamedDataType =
        <State as specta::NamedType>::definition_named_data_type(specta::DefOpts {
            parent_inline: false,
            type_map: &mut type_map,
        })?;
    let _: specta::functions::FunctionDataType = {
        let type_map = &mut type_map;
        specta::internal::fn_datatype!(type_map, compare)?
    };
    Ok(())
}
