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

#[derive(bon::Builder)]
pub struct Request<T = u16>
where
    T: Clone,
{
    #[builder(into)]
    pub user_name: String,
    pub data: T,
    pub page: Option<u16>,
    #[builder(default, setters(name = retry))]
    pub retries: u8,
}

pub fn request() -> Request<u32> {
    let builder = Request::<u32>::builder().user_name("Alice");
    let _: RequestBuilder<u32, request_builder::SetUserName> = builder;
    let request = builder.maybe_page(Some(2)).data(10).retry(1).build();
    let _: Request<u32> = Request::builder()
        .data(1u32)
        .page(2)
        .maybe_retry(None)
        .user_name("Bob")
        .build();
    request
}

#[derive(bon::Builder)]
#[builder(state_mod = fields)]
pub struct Job {
    #[builder(start_fn)]
    pub id: u32,
    #[builder(required)]
    pub item: Option<String>,
    #[builder(skip)]
    pub done: bool,
}

pub fn job() -> Job {
    let job = Job::builder(3).item(None).build();
    job
}

#[derive(bon::Builder)]
pub struct Counter {
    #[builder(with = |n: u8| n as u32, setters(some_fn = count, option_fn(name = optional_count)))]
    pub value: Option<u32>,
    #[builder(required, with = Some)]
    pub total: Option<u16>,
}

pub fn counter() -> Counter {
    let _ = Counter::builder().count(2u8).total(3).build();
    Counter::builder()
        .total(5)
        .optional_count(Some(4u8))
        .build()
}

#[derive(bon::Builder)]
pub struct Port {
    #[builder(with = |s: &str| -> Result<_, std::num::ParseIntError> { s.parse() })]
    pub number: u16,
    pub secure: bool,
}

pub fn port() -> Result<Port, std::num::ParseIntError> {
    Ok(Port::builder().number("443")?.secure(true).build())
}

#[bon::builder]
pub fn report_title() -> String {
    "done".into()
}

pub fn title() -> String {
    let builder: ReportTitleBuilder = report_title();
    builder.call()
}

#[derive(bon::Builder)]
pub struct Node<T> {
    #[builder(name = "text", getter)]
    pub body: T,
    #[builder(setters(name = "child"), getter)]
    pub next: Option<Box<Self>>,
}

pub fn node() -> Node<String> {
    let leaf = Node::builder().text("leaf".to_owned()).build();
    let parent = Node::builder().text("parent".to_owned()).child(Box::new(leaf));
    let _: Option<&Box<Node<String>>> = parent.get_next();
    let _: &String = parent.get_text();
    parent.build()
}

#[derive(bon::Builder)]
pub struct Tree {
    #[builder(finish_fn)]
    pub parent: Option<(u8, Box<Self>)>,
    #[builder(getter)]
    pub children: Vec<(String, Self)>,
}

pub fn tree() -> Tree {
    let builder = Tree::builder().children(Vec::new());
    let _: &Vec<(String, Tree)> = builder.get_children();
    builder.build(None)
}
