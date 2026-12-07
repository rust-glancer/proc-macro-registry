macro_rules! Display {
    derive() ($d:struct_or_enum) => {
        ${let implementation = match d.type_generics {
            () => {
                impl ::core::fmt::Display for ${d.name} ${d.where_clause} {
                    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { unimplemented!() }
                }
            };
            _ => {};
        } { $implementation }}
    };
}
