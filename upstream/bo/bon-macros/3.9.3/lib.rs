#[cfg(test)]
mod tests {
    use bon::{Builder as DeriveBuilder, bon, builder, map as make_map, set as make_set};
    use std::collections::{BTreeMap, BTreeSet};

    fn initial_status() -> bool {
        false
    }

    fn initial_index() -> usize {
        3
    }

    fn convert(value: u8) -> Option<u8> {
        Some(value)
    }

    #[derive(DeriveBuilder)]
    #[builder(builder_type = ReportFactory, start_fn = begin, finish_fn = finish)]
    pub struct Report {
        #[builder(start_fn, into)]
        title: String,
        #[builder(finish_fn, into)]
        copies: u32,
        chapters: Option<u32>,
        #[builder(skip = initial_status())]
        status: bool,
        #[builder(default = initial_index())]
        index: usize,
    }

    #[derive(DeriveBuilder)]
    struct ReportData {
        #[builder(required, with = |value: u8| convert(value))]
        data: Option<u8>,
    }

    #[builder(builder_type = RenderFactory, start_fn = begin_render, finish_fn = render)]
    pub fn render_report() -> String {
        String::from("done")
    }

    #[builder(builder_type = ReportIdFactory)]
    pub fn report_id() -> u32 {
        1
    }

    pub struct ReportCount {
        count: u32,
    }

    #[bon]
    impl ReportCount {
        #[builder(builder_type = CountFactory, start_fn = create)]
        pub fn new() -> Self {
            Self { count: 2 }
        }
    }

    struct ExplicitCrate;

    #[bon(crate = ::bon)]
    impl ExplicitCrate {
        #[builder]
        fn new() -> Self {
            Self
        }
    }

    #[test]
    fn builder_entry_points_and_positional_inputs() {
        let builder: ReportFactory = Report::begin("summary");
        let report: Report = builder.finish(2u8);
        assert_eq!(report.title, "summary");
        assert_eq!(report.copies, 2);
        assert_eq!(report.chapters, None);
        assert!(!report.status);
        assert_eq!(report.index, 3);
        assert_eq!(ReportData::builder().data(5).build().data, Some(5));

        assert_eq!(render_report(), "done");
        assert_eq!(begin_render().render(), "done");
        assert_eq!(report_id().call(), 1);
        assert_eq!(ReportCount::new().count, 2);
        assert_eq!(ReportCount::create().build().count, 2);
        let _ = ExplicitCrate::builder().build();
    }

    #[test]
    fn collection_type_and_conversions_come_from_the_caller() {
        let key = String::from("a");
        let mapping: BTreeMap<String, String> = make_map! {
            key: "one",
            format!("b{}", 2): "two",
        };
        assert_eq!(&mapping["a"], "one");
        assert_eq!(&mapping["b2"], "two");

        let first_value = "first";
        let values: BTreeSet<String> = make_set![first_value, format!("second-{}", 2),];
        assert!(values.contains("first"));
        assert!(values.contains("second-2"));
        let empty: BTreeSet<String> = make_set![];
        assert!(empty.is_empty());
    }
}
