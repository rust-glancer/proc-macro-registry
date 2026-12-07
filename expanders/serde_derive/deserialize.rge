macro_rules! Deserialize {
    derive() ($d:struct_or_enum) => {} reads {
        ${for f in d.all_fields
          let [opt] = f.options(serde, (with = $p:literal))
          { path_in_string(${opt.p}, module); }}
    };
}
