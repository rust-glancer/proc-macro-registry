use maud::{Markup, html as markup};

pub fn title(name: &str) -> Markup {
    markup! { p { (name) } }
}

pub fn adjacent(name: &str, age: u32) -> Markup {
    maud_macros::html! { (name) (age) }
}

pub fn greeting(name: &str) -> Markup {
    markup! { p.greeting { "Hello, " (name) "!" } }
}
