use axohtml::{dom::DOMTree, html};

pub fn notice() -> DOMTree<String> {
    html!(<div>"Ready"</div> : String)
}

pub fn empty() -> DOMTree<String> {
    html!(<br /> : String)
}
