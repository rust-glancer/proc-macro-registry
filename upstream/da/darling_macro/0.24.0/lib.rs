#[cfg(test)]
use darling as meta;

#[cfg(test)]
mod tests {
    use darling::export::syn::{self, parse_quote};
    use darling::{FromDeriveInput, FromMeta};
    use darling::{FromDeriveInput as ParseInput, FromMeta as ParseOptions};

    fn read_label(meta: &syn::Meta) -> darling::Result<String> {
        String::from_meta(meta).map(|label| label.to_uppercase())
    }

    fn normalize(mut label: String) -> String {
        label.make_ascii_uppercase();
        label
    }

    fn validate(options: Transformed) -> darling::Result<Transformed> {
        if options.name.is_empty() {
            Err(darling::Error::custom("expected a name"))
        } else {
            Ok(options)
        }
    }

    #[derive(ParseOptions)]
    #[darling(and_then = "validate")]
    struct Transformed {
        #[darling(map = normalize)]
        name: String,
    }

    #[derive(ParseOptions)]
    #[darling(crate = crate::meta, derive_syn_parse)]
    struct Options {
        #[darling(rename = "name", with = "read_label")]
        label: String,
        #[darling(default)]
        enabled: bool,
    }

    #[derive(ParseOptions)]
    #[darling(derive_syn_parse = false)]
    struct NoParse {
        value: String,
    }

    #[derive(ParseOptions)]
    enum Mode {
        #[darling(word)]
        Fast,
        Named {
            name: String,
        },
    }

    fn fallback() -> Option<Label> {
        Some(Label {
            value: "none".into(),
        })
    }

    fn read_expr(expr: &syn::Expr) -> darling::Result<Label> {
        String::from_expr(expr).map(|value| Label { value })
    }

    #[derive(ParseOptions)]
    #[darling(from_none = fallback, from_expr = read_expr)]
    struct Label {
        value: String,
    }

    #[derive(ParseOptions)]
    struct Enabled;

    #[derive(ParseOptions)]
    struct Wrapped(String);

    #[derive(ParseOptions)]
    #[darling(crate = "crate::meta", transparent)]
    struct NamedWrapper {
        value: String,
    }

    #[derive(ParseInput)]
    #[darling(attributes(settings), forward_attrs(doc), supports(struct_named))]
    struct Input {
        ident: syn::Ident,
        attrs: Vec<syn::Attribute>,
        #[darling(with = read_label)]
        label: String,
    }

    #[test]
    fn reads_meta_and_derive_input() {
        let options: Options = parse_quote!(name = "service");
        assert_eq!(options.label, "SERVICE");
        assert!(!options.enabled);

        let transformed = Transformed::from_meta(&parse_quote!(options(name = "service"))).unwrap();
        assert_eq!(transformed.name, "SERVICE");
        assert!(Transformed::from_meta(&parse_quote!(options(name = ""))).is_err());

        let plain = NoParse::from_meta(&parse_quote!(options(value = "plain"))).unwrap();
        assert_eq!(plain.value, "plain");
        assert!(matches!(Mode::from_string("fast"), Ok(Mode::Fast)));
        let Mode::Named { name } =
            Mode::from_meta(&parse_quote!(mode(named(name = "example")))).unwrap()
        else {
            panic!("expected the named mode");
        };
        assert_eq!(name, "example");

        assert!(matches!(Mode::from_word(), Ok(Mode::Fast)));
        assert_eq!(Label::from_none().unwrap().value, "none");
        assert_eq!(Label::from_expr(&parse_quote!("ok")).unwrap().value, "ok");
        Enabled::from_word().unwrap();
        let wrapped = Wrapped::from_meta(&parse_quote!(name = "wrapped")).unwrap();
        assert_eq!(wrapped.0, "wrapped");
        let named = NamedWrapper::from_meta(&parse_quote!(name = "named")).unwrap();
        assert_eq!(named.value, "named");

        let input = Input::from_derive_input(&parse_quote! {
            #[doc = "forwarded"]
            #[settings(label = "type")]
            struct Example { field: bool }
        })
        .unwrap();
        assert_eq!(input.ident, "Example");
        assert!(input.attrs[0].path().is_ident("doc"));
        assert_eq!(input.label, "TYPE");
    }

    #[derive(darling::FromField)]
    #[darling(attributes(options))]
    struct FieldOptions {
        ident: Option<syn::Ident>,
        #[darling(with = "read_label")]
        label: String,
        #[darling(rename = "timeout", default)]
        duration: u64,
    }

    #[derive(darling::FromVariant)]
    #[darling(crate = crate::meta, supports(unit, newtype))]
    struct VariantOptions {
        ident: syn::Ident,
    }

    #[derive(darling::FromTypeParam)]
    #[darling(attributes(options), from_ident)]
    struct TypeOptions {
        ident: syn::Ident,
        default: Option<syn::Type>,
        explicit: bool,
    }

    impl From<syn::Ident> for TypeOptions {
        fn from(ident: syn::Ident) -> Self {
            Self {
                ident,
                default: None,
                explicit: false,
            }
        }
    }

    #[derive(darling::FromAttributes)]
    #[darling(attributes(options), forward_attrs(doc))]
    struct AttributeOptions {
        attrs: Vec<syn::Attribute>,
        flag: bool,
    }

    #[derive(darling::FromAttributes)]
    struct Wrapper(AttributeOptions);

    #[test]
    fn reads_fields_variants_type_parameters_and_attributes() {
        use darling::{FromAttributes, FromField, FromTypeParam, FromVariant};

        let field = FieldOptions::from_field(&parse_quote!(
            #[options(label = "field")]
            value: String
        ))
        .unwrap();
        assert_eq!(field.ident.unwrap(), "value");
        assert_eq!(field.label, "FIELD");
        assert_eq!(field.duration, 0);

        let variant = VariantOptions::from_variant(&parse_quote!(Unit)).unwrap();
        assert_eq!(variant.ident, "Unit");

        let declaration: syn::DeriveInput = parse_quote! {
            struct Example<#[options(explicit)] T = String>(T);
        };
        let ty = declaration.generics.type_params().next().unwrap();
        let options = TypeOptions::from_type_param(ty).unwrap();
        assert_eq!(options.ident, "T");
        assert!(options.default.is_some());
        assert!(options.explicit);

        let attrs: Vec<syn::Attribute> = parse_quote!(
            #[options(flag)]
            #[doc = "forwarded"]
        );
        let Wrapper(options) = Wrapper::from_attributes(&attrs).unwrap();
        assert!(options.flag);
        assert!(options.attrs[0].path().is_ident("doc"));
    }

    #[cfg(feature = "check-negative")]
    fn parse_is_opt_in() {
        fn needs_parse<T: syn::parse::Parse>() {}
        needs_parse::<NoParse>(); // expected-error E0277
    }
}
