macro_rules! From {
    derive() ($e:enum_item) => {
        ${when none {
              for sibling in e.variants
              for marker in sibling.attrs(from)
              let [] = sibling.attrs(#[from(skip)])
              let [] = sibling.attrs(#[from(ignore)])
          }
          for v in e.variants
          let [] = v.attrs(from)
          let [f] = v.fields
          {
              impl ${e.impl_generics} ::core::convert::From<${f.ty}>
                  for ${e.name}${e.type_generics} ${e.where_clause} {
                  fn from(_: ${f.ty}) -> Self { unimplemented!() }
              }
          }}
        ${for v in e.variants
          let [_] = v.attrs(from)
          let [_] = v.attrs(#[from])
          let [f] = v.fields
          {
              impl ${e.impl_generics} ::core::convert::From<${f.ty}>
                  for ${e.name}${e.type_generics} ${e.where_clause} {
                  fn from(_: ${f.ty}) -> Self { unimplemented!() }
              }
          }}
    };
}
