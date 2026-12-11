use ramhorns::{encoding::Encoder, Content as TemplateContent};

fn render_headline<E: Encoder>(value: &str, encoder: &mut E) -> Result<(), E::Error> {
    encoder.write_escaped(value)
}

#[derive(TemplateContent)]
pub struct Attribution {
    pub author: String,
}

#[derive(TemplateContent)]
#[ramhorns(rename_all = "camelCase")]
pub struct Page {
    #[ramhorns(rename = "title", callback = render_headline)]
    pub headline: String,
    pub file_name: String,
    #[ramhorns(flatten)]
    pub attribution: Attribution,
    #[ramhorns(skip)]
    pub cache: u32,
}

#[test]
fn the_public_derive_alias_renders_named_and_flattened_fields() {
    let template =
        ramhorns::Template::new("{{title}} — {{fileName}} by {{author}}{{cache}}").unwrap();
    let page = Page {
        headline: "News".into(),
        file_name: "front".into(),
        attribution: Attribution {
            author: "Ada".into(),
        },
        cache: 2,
    };
    assert_eq!(template.render(&page), "News — front by Ada");
}
