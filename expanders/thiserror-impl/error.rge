macro_rules! Error {
    derive() ($d:struct_or_enum) => {
        ${for f in d.all_fields
          let [_] = f.parent.fields
          let [_] = f.attrs(#[from])
          let source = match f.ty.last_segment {
              (Option $(::)? < $inner:ty $(,)? >) => { $inner };
              _ => { ${f.ty} };
          }
          {
              impl ${d.impl_generics} ::core::convert::From<${source}>
                  for ${d.name}${d.type_generics} ${d.where_clause} {
                  fn from(_: ${source}) -> Self { unimplemented!() }
              }
          }}
    };
}
