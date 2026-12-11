pub mod feature_alpha {
    pub struct Marker;
}

ident_str::ident_str! {
    #f = "feature_alpha" => {
        #[doc(hidden)]
        pub use #f as module;
    }
}

ident_str::ident_str! {
    #name = "hello_world" =>
    pub fn #name() -> &'static str {
        stringify!(#name)
    }
}

ident_str::ident_str! {
    #handler = concat!(stringify!(route), "_extra") => {
        pub fn #handler(value: u32) -> u32 { value + 1 }
    }
}

pub fn test_message() -> (&'static str, u32) {
    (hello_world(), route_extra(0))
}
