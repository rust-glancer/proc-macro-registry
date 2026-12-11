use yew::Html;
use yew_template::template_html;

pub fn label(title: &'static str) -> Html {
    template_html!("templates/label.html", title = title)
}

pub fn mixed(title: &'static str, description: &'static str) -> Html {
    template_html!("templates/mixed.html", title, caption = description)
}
