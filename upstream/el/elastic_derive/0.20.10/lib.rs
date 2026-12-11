extern crate elastic_types;
extern crate self as elastic;

pub mod types {
    pub use elastic_types::*;
}
#[macro_use]
extern crate elastic_derive;

#[derive(ElasticDateFormat)]
#[elastic(date_format = "yyyy-MM-dd", date_format_name = "calendar_date")]
pub struct Calendar;

pub fn name() -> &'static str {
    <Calendar as elastic::types::derive::DateFormat>::name()
}
