#[derive(acorn_macros::With)]
pub struct Config<T> {
    pub port: u16,
    #[with(private)]
    pub cache: T,
    #[with(public, some)]
    pub host: Option<String>,
    #[with(skip)]
    pub hidden: bool,
}

#[macro_export]
macro_rules! build_query {
    ($($input:tt)*) => {
        (String::new(), Vec::<String>::new())
    };
}

pub mod io {
    pub mod database {
        pub type SelectQuery = (String, Vec<String>);

        pub trait RowMetadata {
            fn fields() -> &'static [&'static str];
        }

        pub mod macros {
            pub use crate::build_query;
        }

        pub mod backend {
            pub fn params_from_iter(params: Vec<String>) -> Vec<String> {
                params
            }
        }
    }
}

#[derive(acorn_macros::DatabaseRow)]
#[row(table = "people", order_by = "id ASC")]
pub struct Person {
    pub id: u32,
    pub name: String,
}
