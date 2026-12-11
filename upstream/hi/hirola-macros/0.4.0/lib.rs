use hirola::dom::Dom;
use hirola::prelude::{component, html};

#[component]
pub fn Panel(child: Dom) -> Dom {
    html!(<div>{child}</div>)
}

pub fn text() -> Dom {
    html!(<p>"Ready"</p>)
}
