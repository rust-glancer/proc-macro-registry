macro_rules! Parser {
    derive() ($s:named_struct) => {} reads {
        ${for f in s.fields
          let [opt] = f.options(arg, (value_parser = $p:expr))
          { expr(${opt.p}); }}
    };
}
