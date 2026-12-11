pub fn headline(title: &str) -> String {
    rusty_html::html! { <h1>{title.to_owned()}</h1> }
}
