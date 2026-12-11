use yew_style_in_rs::css::StyleId;

pub fn preview() -> StyleId {
    yew_style_in_rs::style! {
        let preview = css! { "color: red;" };
    }
    preview
}

pub fn output_style() -> StyleId {
    yew_style_in_rs_macro::style_with_write! {
        let output = css! { "color: blue;" };
    }
    output
}
