macro_rules! Display {
    derive() ($d:struct_or_enum) => {
        impl ${d.impl_generics} ::core::fmt::Display for ${d.name}${d.type_generics} ${d.where_clause} {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { unimplemented!() }
        }
    };
}
