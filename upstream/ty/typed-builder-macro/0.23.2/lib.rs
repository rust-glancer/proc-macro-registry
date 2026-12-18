#[cfg(test)]
mod tests {
    use typed_builder::TypedBuilder as Builder;

    fn fallback() -> Option<u32> {
        Some(10)
    }

    #[derive(Builder)]
    pub struct Request {
        #[builder(setter(into))]
        path: String,
        #[builder(default = fallback(), setter(strip_option))]
        limit: Option<u32>,
    }

    #[derive(Builder)]
    struct Load {
        #[builder(default, setter(skip))]
        hidden: bool,
    }

    #[derive(Builder)]
    #[builder(
        builder_type(name = Factory),
        builder_method(name = start),
        build_method(name = finish, into = Wrap)
    )]
    struct Item {
        enabled: bool,
    }

    struct Wrap(Item);

    impl From<Item> for Wrap {
        fn from(value: Item) -> Self {
            Self(value)
        }
    }

    #[test]
    fn builder_state_and_defaults() {
        let ready: RequestBuilder<((String,), ())> = Request::builder().path("report.json");
        let defaulted = ready.clone().build();
        assert_eq!(defaulted.path, "report.json");
        assert_eq!(defaulted.limit, Some(10));
        let specified = Request::builder().limit(20).path("config.json").build();
        assert_eq!(specified.path, "config.json");
        assert_eq!(specified.limit, Some(20));
        assert!(!Load::builder().build().hidden);
        let item: Wrap = Item::start().enabled(true).finish();
        assert!(item.0.enabled);
    }

    #[cfg(feature = "check-negative")]
    #[test]
    fn required_field_cannot_be_left_unset() {
        let _ = Request::builder().limit(20).build(); // expected-error E0061
    }
}

#[cfg(test)]
mod additional_states {
    #[derive(typed_builder::TypedBuilder)]
    struct Settings {
        width: u8,
        #[builder(default, setter(skip))]
        hidden: bool,
        height: u8,
        #[builder(default)]
        border: bool,
    }

    #[derive(typed_builder::TypedBuilder)]
    struct Flags {
        #[builder(default)]
        verbose: bool,
        #[builder(setter(strip_bool))]
        quiet: bool,
    }

    #[test]
    fn setters_work_in_any_order_and_defaults_allow_build() {
        let settings = Settings::builder().border(true).height(2).width(1).build();
        assert_eq!((settings.width, settings.height), (1, 2));
        assert!(settings.border);
        assert!(!settings.hidden);

        let defaults = Settings::builder().width(1).height(2).build();
        assert!(!defaults.border);

        let flags = Flags::builder().build();
        assert!(!flags.verbose);
        assert!(!flags.quiet);
    }
}

#[cfg(test)]
mod generics {
    #[derive(typed_builder::TypedBuilder)]
    struct Packet<'a, T: Clone = u8, const N: usize = 2>
    where
        T: 'a,
    {
        label: &'a str,
        #[builder(default, setter(strip_option(fallback = maybe_data)))]
        data: Option<[T; N]>,
        #[builder(setter(into, strip_bool(fallback = set_verbose)))]
        verbose: bool,
    }

    #[test]
    fn generic_builders_and_fallback_setters() {
        let packet = Packet::<u8, 2>::builder().label("log").data([1, 2]).build();
        assert_eq!(packet.label, "log");
        assert_eq!(packet.data, Some([1, 2]));
        assert!(!packet.verbose);

        let ready = Packet::<u8, 2>::builder()
            .set_verbose(false)
            .maybe_data(None);
        let packet = ready.label("empty").build();
        assert_eq!(packet.data, None);
        assert!(!packet.verbose);
    }
}

#[cfg(test)]
mod setter_names {
    #[derive(typed_builder::TypedBuilder)]
    struct Query {
        q: String,
        #[builder(setter(transform = |from: u8| from as u32))]
        index: u32,
        sort: bool,
        #[builder(
            default,
            setter(
                prefix = "set_",
                suffix = "_to",
                strip_option(fallback_prefix = "maybe_")
            )
        )]
        limit: Option<u16>,
    }

    #[test]
    fn transformed_and_renamed_setters_keep_the_other_fields() {
        let ready = Query::builder().sort(true).index(3u8).q(String::new());
        let query = ready.clone().set_limit_to(2).build();
        assert!(query.sort && query.q.is_empty());
        assert_eq!((query.index, query.limit), (3, Some(2)));
        assert_eq!(ready.maybe_limit(None).build().limit, None);
    }
}
