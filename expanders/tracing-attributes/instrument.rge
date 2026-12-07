macro_rules! instrument {
    attr($($args:tt)*) ($function:fn_item) => { $function } reads {
        ${for option in args.entries((skip_all)) { note(${option.head}, skip_all); }}
        ${for option in args.entries((skip($($names:tt)*))) {
            note(${option.head}, skip);
            ${for p in option.names.entries(($name:ident)) { parameter(${p.name}); }}
        }}
        ${for option in args.entries((fields($($fields:tt)*))) {
            note(${option.head}, fields);
            ${for field in option.fields.entries(
                ($(%)? $(?)? $($part:ident).+ = %$value:expr),
                ($(%)? $(?)? $($part:ident).+ = ?$value:expr),
                ($(%)? $(?)? $($part:ident).+ = $value:expr),
                (%$value:expr),
                (?$value:expr)
            ) { expr(${field.value}); }}
        }}
    };
}
