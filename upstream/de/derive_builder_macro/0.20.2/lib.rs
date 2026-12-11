#[cfg(test)]
mod tests {
    use derive_builder::Builder as DeriveBuilder;

    #[derive(DeriveBuilder)]
    pub struct Limits {
        pub limit: u32,
    }

    #[derive(DeriveBuilder)]
    #[builder(
        pattern = "owned",
        setter(into, strip_option),
        build_fn(validate = "validate")
    )]
    pub struct Request {
        path: std::option::Option<String>,
        #[builder(pattern = "immutable", setter(into = false))]
        code: u16,
        #[builder(setter(skip))]
        hidden: u32,
        #[builder(setter(custom), default)]
        custom: bool,
        #[builder(setter(name = "choose"))]
        renamed: u32,
    }

    #[derive(DeriveBuilder)]
    #[builder(setter(skip))]
    struct Overrides {
        #[builder(setter)]
        enabled: bool,
        #[builder(setter(strip_option), try_setter)]
        count: Option<u8>,
        hidden: bool,
    }

    fn validate(_request: &RequestBuilder) -> Result<(), String> {
        Ok(())
    }

    #[derive(DeriveBuilder)]
    #[builder(custom_constructor, build_fn(skip))]
    struct Manual {
        enabled: bool,
    }

    impl ManualBuilder {
        fn new() -> Self {
            Self::create_empty()
        }

        fn finish(self) -> Manual {
            Manual {
                enabled: self.enabled.unwrap_or_default(),
            }
        }
    }

    #[test]
    fn builder_patterns_and_setter_options() {
        let mut builder = LimitsBuilder::default();
        let _: &mut LimitsBuilder = builder.limit(7);
        let limits: Result<Limits, LimitsBuilderError> = builder.build();
        assert_eq!(limits.unwrap().limit, 7);

        let request = RequestBuilder::default()
            .path("report.json")
            .code(200)
            .choose(1_u32)
            .build()
            .unwrap();
        assert_eq!(request.path.as_deref(), Some("report.json"));
        assert_eq!(request.code, 200);
        assert_eq!(request.hidden, 0);
        assert!(!request.custom);
        assert_eq!(request.renamed, 1);

        let mut builder = OverridesBuilder::default();
        builder.enabled(true).try_count(7_u16).unwrap();
        assert!(builder.try_count(256_u16).is_err());
        let overrides = builder.build().unwrap();
        assert!(overrides.enabled);
        assert_eq!(overrides.count, Some(7));
        assert!(!overrides.hidden);

        let mut builder = ManualBuilder::new();
        builder.enabled(true);
        assert!(builder.finish().enabled);
    }
}
