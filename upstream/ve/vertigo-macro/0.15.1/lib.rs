use vertigo::AttrGroup;

#[derive(vertigo::AutoJsJson)]
pub struct Model {
    #[js_json(rename = "label")]
    pub title: String,
    #[js_json(default)]
    pub count: u32,
}

#[vertigo::component]
#[allow(non_snake_case)]
pub fn Card(title: String, attrs: AttrGroup) {
    let _ = attrs;
    vertigo::dom!(<div>{title}</div>)
}

#[vertigo::main]
fn app() -> vertigo::DomNode {
    Card {
        title: String::from("Hello"),
    }
    .mount()
}

#[vertigo::store]
pub fn title() -> String {
    String::from("Hello")
}

#[vertigo::store(all = all_pages)]
pub fn page(key: String) -> String {
    format!("Page {key}")
}

pub fn examples() {
    let label = String::from("Demo");
    let _callback = vertigo::bind!(label, || label.len());
    let _rc = vertigo::bind_rc!(label, |count: usize| label.len() + count);
    let _spawn = vertigo::bind_spawn!(label, || async move {
        let _ = label;
    });
    let _element = vertigo::dom_element!(<span>{"Demo"}</span>);
    let _debug = vertigo::dom_debug!(<span>"Demo"</span>);
    let _classes = vertigo::tw!("flex");
    let _location = vertigo::js!(document.location.href);
}

pub fn asset_url() -> String {
    vertigo::include_static!("./lib.rs")
}
