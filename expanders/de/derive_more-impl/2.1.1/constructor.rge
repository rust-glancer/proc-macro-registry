macro_rules! Constructor {
    derive() ($s:named_struct) => {
        impl ${s.impl_generics} ${s.name}${s.type_generics} ${s.where_clause} {
            pub const fn new(${for f in s.fields sep(,) { ${f.name}: ${f.ty} }}) -> Self {
                unimplemented!()
            }
        }
    };
    derive() ($s:tuple_struct) => {
        impl ${s.impl_generics} ${s.name}${s.type_generics} ${s.where_clause} {
            pub const fn new(${for f in s.fields sep(,) { _: ${f.ty} }}) -> Self { unimplemented!() }
        }
    };
    derive() ($s:unit_struct) => {
        impl ${s.impl_generics} ${s.name}${s.type_generics} ${s.where_clause} {
            pub const fn new() -> Self { unimplemented!() }
        }
    };
}
