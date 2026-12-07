macro_rules! input {
    attr($($args:tt)*) ($s:named_struct) => {
        ${when none { let [_] = args.entries((key = $ty:ty)) } { $s }}
        ${let [key] = args.entries((key = $ty:ty))
          let runtime = match args.entry(path, (crate = $path:path)) {
            ($path:path) => { $path };
            _ => { ::ajika };
        } {
        ${s.outer_attrs} ${s.vis} struct ${s.name} { key: ${key.ty} }
        impl ${s.name} {
            pub fn at(key: ${key.ty}) -> Self { unimplemented!() }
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
    } reads {
        ${for key in args.entries((key = $ty:ty)) { note(${key.head}, key); }}
        ${let runtime = match args.entry(path, (crate = $path:path)) {
            ($path:path) => { $path };
            _ => { ::ajika };
        } let options = match args {
            _ => {
                (${args}),
                ${for f in s.fields for helper in f.attrs(#[input($($opts:tt)*)]) {
                    (${helper.opts}),
                }}
            };
        } for group in options.entries((($($opts:tt)*)))
          for policy in group.opts.entries((durability = $value:path))
          let read = match policy.value {
              (Low) => { expr($runtime::Durability::${policy.value}); };
              (Medium) => { expr($runtime::Durability::${policy.value}); };
              (High) => { expr($runtime::Durability::${policy.value}); note(${policy.value}, high); };
              _ => { expr(${policy.value}); };
          } {
            note(${policy.head}, durability, $runtime::Durability);
            $read
        }}
    };
}
