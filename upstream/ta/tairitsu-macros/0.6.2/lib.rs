use tairitsu_macros::{component, define_props, export_wit, rsx, WitCommand};
use tairitsu_vdom::VNode;

#[define_props]
pub struct Props {
    pub title: String = String::from("Title"),
    pub count: Option<u32>,
}

#[component]
pub fn panel(props: Props) -> VNode {
    rsx! { div { {props.title} } }
}

#[derive(WitCommand)]
#[wit_response(u32)]
pub enum Counter {
    ReadCount { id: u32 },
}

#[export_wit]
pub fn request(input: String) -> Result<String, String> {
    Ok(input)
}
