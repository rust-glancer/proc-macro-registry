markup::define! {
    Banner(title: String) { header { @title } }
}

pub fn banner() -> String {
    Banner {
        title: "Status".to_owned(),
    }
    .to_string()
}

pub fn welcome() -> markup::DynRender<'static> {
    markup::new! { span { @"Welcome" } }
}
