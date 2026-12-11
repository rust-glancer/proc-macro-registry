pub fn label(label: &str) -> web_sys::Element {
    typhoon_macro::tp!(p.text(label))
}

pub fn pair(first: web_sys::Element, second: web_sys::Element) -> web_sys::Element {
    typhoon_macro::tp!(div { "before" (first) (second) "after" })
}
