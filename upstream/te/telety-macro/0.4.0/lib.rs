mod model {
    use telety::telety;

    #[telety(crate::model)]
    pub struct Public;

    #[telety(crate::model, telety_path = "::telety", visibility = "pub(crate)")]
    pub(crate) enum Mode {
        Fast,
    }

    pub(crate) use __telety_alias_map_Mode::AliasSelf__Mode as ModeAlias;
    pub use __telety_alias_map_Public::AliasSelf__Public as PublicAlias;
}

pub(crate) fn values() -> (model::PublicAlias, model::ModeAlias) {
    (model::Public, model::Mode::Fast)
}

struct Missing;

telety::util::try_invoke!(
    self::Missing!("macro");
    impl Missing {
        fn text() -> &'static str {
            "fallback"
        }
    }
);

pub fn message() -> &'static str {
    Missing::text()
}
