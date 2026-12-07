macro_rules! input {
    attr(key = $key:ty $(, $($rest:tt)*)?) ($s:named_struct) => {
        ${let runtime = match rest {
            (crate = $path:path $(, $($more:tt)*)?) => { $path };
            (durability = $d:ident, crate = $path:path $(,)?) => { $path };
            _ => { ::ajika };
        } {
        ${s.outer_attrs} ${s.vis} struct ${s.name} { key: $key }
        impl ${s.name} {
            pub fn at(key: $key) -> Self { unimplemented!() }
            pub fn forget_all(&self, update: &mut $runtime::InputUpdate) {}
            ${for f in s.fields let [] = f.options(input, (arc)) {
                pub fn ${f.name}<S: $runtime::Services>(&self, db: &$runtime::Db<'_, S>) -> $runtime::Result<${f.ty}> { unimplemented!() }
                pub fn ${concat(set_, ${f.name})}(&self, update: &mut $runtime::InputUpdate, value: ${f.ty}) -> $runtime::Result<()> { unimplemented!() }
            }}
            ${for f in s.fields let [_] = f.options(input, (arc)) {
                pub fn ${f.name}<S: $runtime::Services>(&self, db: &$runtime::Db<'_, S>) -> $runtime::Result<::std::sync::Arc<${f.ty}>> { unimplemented!() }
                pub fn ${concat(set_, ${f.name})}(&self, update: &mut $runtime::InputUpdate, value: impl ::core::convert::Into<::std::sync::Arc<${f.ty}>>) -> $runtime::Result<()> { unimplemented!() }
            }}
        }
        }}
    };
}
