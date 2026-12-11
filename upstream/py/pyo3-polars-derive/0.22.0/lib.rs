use pyo3_polars::derive::polars_expr;
use pyo3_polars::export::{
    polars_core::prelude::{Field, Series},
    polars_error::PolarsResult,
};

#[polars_expr(output_type = UInt32)]
fn first_fixed(inputs: &[Series]) -> PolarsResult<Series> {
    Ok(inputs[0].clone())
}

fn schema(fields: &[Field]) -> PolarsResult<Field> {
    Ok(fields[0].clone())
}

#[polars_expr(output_type_func = schema)]
fn first_dynamic(inputs: &[Series]) -> PolarsResult<Series> {
    Ok(inputs[0].clone())
}

fn schema_with_kwargs(fields: &[Field], _kwargs: ()) -> PolarsResult<Field> {
    Ok(fields[0].clone())
}

#[polars_expr(output_type_func_with_kwargs = schema_with_kwargs)]
fn first_with_kwargs(inputs: &[Series], kwargs: ()) -> PolarsResult<Series> {
    let () = kwargs;
    Ok(inputs[0].clone())
}
