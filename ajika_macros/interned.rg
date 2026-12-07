macro_rules! interned {
    attr($($args:tt)*) ($s:named_struct) => {
        ${let runtime = match args {
            (crate = $path:path $(, $($rest:tt)*)?) => { $path };
            (name = $name:literal, crate = $path:path $(,)?) => { $path };
            _ => { ::ajika };
        } {
            ${s.outer_attrs} ${s.vis} struct ${s.name}(u32);
            impl ${s.name} {
                pub fn new(interner: &$runtime::Interner, ${for f in s.fields sep(,) { ${f.name}: ${f.ty} }}) -> $runtime::Result<Self> { unimplemented!() }
                pub const fn from_raw(raw: u32) -> Self { unimplemented!() }
                pub const fn as_raw(self) -> u32 { unimplemented!() }
                ${for f in s.fields {
                    pub fn ${f.name}(self, interner: &$runtime::Interner) -> $runtime::Result<${f.ty}> { unimplemented!() }
                }}
            }
        }}
    };
}
