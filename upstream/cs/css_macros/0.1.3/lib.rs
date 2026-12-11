use css_macros::{color, width};
use safe_css::{Color, ToCss, Width};

pub fn style() -> String {
    format!(
        "{}{}",
        color!(Color::rgb(8, 16, 24)),
        width!(Width::Px(10.0))
    )
}
