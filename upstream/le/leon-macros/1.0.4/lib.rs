pub const EMPTY: leon::Template<'static> = leon_macros::template!("");
pub const WELCOME: leon::Template<'static> = leon_macros::template!("Welcome {member}");

pub fn render() -> String {
    WELCOME
        .render(&[("member", "Amina")])
        .expect("the template contains the member key")
}
