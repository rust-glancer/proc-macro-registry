macro_rules! Debug {
    derive() ($d:struct_or_enum) => {
        ${let implementation = match d.type_generics {
            () => {
                impl ::core::fmt::Debug for ${d.name} ${d.where_clause} {
                    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result { unimplemented!() }
                }
            };
            _ => {};
        } { $implementation }}
    };
}
