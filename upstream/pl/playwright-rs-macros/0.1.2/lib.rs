use playwright_rs_macros::locator;

pub const fn selectors() -> [&'static str; 2] {
    [
        locator!("button[disabled]"),
        locator!(r#"text="go [back]""#),
    ]
}
